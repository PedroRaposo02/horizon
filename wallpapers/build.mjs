// Puts the wallpapers together: node build.mjs [name ...]
// src/engine.js + src/scenes.json + previews/<name>.jpg  ->  ready/horizon-<name>/
// Each folder in ready/ is a complete Wallpaper Engine project. Never edit ready/ by hand.
import { readFileSync, writeFileSync, mkdirSync, copyFileSync, rmSync, existsSync } from 'node:fs';
import { dirname, join } from 'node:path';
import { fileURLToPath } from 'node:url';

const root = dirname(fileURLToPath(import.meta.url));
const scenes = JSON.parse(readFileSync(join(root, 'src/scenes.json'), 'utf8'));
const only = process.argv.slice(2);
for (const n of only) if (!scenes[n]) throw Error(`no scene "${n}". There are: ${Object.keys(scenes).join(', ')}`);

const slider = (order, text, value, min, max) => ({ order, text, type: 'slider', value, min, max, fraction: false });
for (const [name, s] of Object.entries(scenes)) {
  if (only.length && !only.includes(name)) continue;
  const out = join(root, 'ready', `horizon-${name}`);
  rmSync(out, { recursive: true, force: true });
  mkdirSync(out, { recursive: true });
  copyFileSync(join(root, 'src/engine.js'), join(out, 'engine.js'));
  writeFileSync(join(out, 'scene.js'), `// Written by build.mjs from src/scenes.json\nwindow.SCENE = ${JSON.stringify(s.scene, null, 2)};\n`);
  // If the graphics card cannot do it, the still picture is shown instead of nothing.
  writeFileSync(join(out, 'index.html'), `<!DOCTYPE html>
<html><head><meta charset="utf-8"><title>${s.title}</title><style>
html,body{margin:0;height:100%;background:#000;overflow:hidden}
canvas{display:block;width:100vw;height:100vh}
.fallback canvas{display:none}
.fallback{background:#000 url(preview.jpg) center/cover}
</style></head><body><canvas id="c"></canvas><script src="scene.js"></script><script src="engine.js"></script></body></html>
`);
  const rgb = [1, 3, 5].map(i => (parseInt(s.accent.slice(i, i + 2), 16) / 255).toFixed(4)).join(' ');
  writeFileSync(join(out, 'project.json'), JSON.stringify({
    title: s.title, type: 'web', file: 'index.html', preview: 'preview.jpg', contentrating: 'Everyone', tags: s.tags, visibility: 'private',
    general: { properties: {
      schemecolor: { order: 0, text: 'ui_browse_properties_scheme_color', type: 'color', value: rgb },
      speed: slider(1, 'Speed %', 100, 0, 300),
      brightness: slider(2, 'Brightness %', 100, 30, 150),
      parallax: slider(3, 'Follow the pointer %', 100, 0, 200),
      heat: slider(4, 'Heat %', 0, 0, 100),
      quality: { order: 5, text: 'Quality', type: 'combo', value: '0.75', options: [
        { label: 'Light', value: '0.5' }, { label: 'Balanced', value: '0.75' }, { label: 'Full', value: '1' }] },
    } },
  }, null, 2) + '\n');
  // For the fork: exact colours, instead of a guess from a picture of the screen. See the design document.
  writeFileSync(join(out, 'vitral.json'), JSON.stringify(s.theme ?? { accent: s.accent }, null, 2) + '\n');
  const pic = join(root, 'previews', `${name}.jpg`);
  if (existsSync(pic)) copyFileSync(pic, join(out, 'preview.jpg'));
  else console.warn(`${name}: previews/${name}.jpg is missing, and Vitral hides wallpapers without one`);
  console.log(`ready/horizon-${name}`);
}
