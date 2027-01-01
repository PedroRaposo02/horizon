// Puts the wallpapers together: node build.mjs [name ...]
// src/engine.js + src/scenes/<name>.js + src/data/<name>.js + src/list.json + previews/<name>.jpg  ->  ready/horizon-<name>/
// Each folder in ready/ is a complete Wallpaper Engine project. Never edit ready/ by hand.
import { readFileSync, writeFileSync, mkdirSync, mkdtempSync, copyFileSync, rmSync, existsSync } from 'node:fs';
import { spawnSync } from 'node:child_process';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const root = dirname(fileURLToPath(import.meta.url));
const scenes = JSON.parse(readFileSync(join(root, 'src/list.json'), 'utf8'));
const only = process.argv.slice(2);
for (const n of only) if (!scenes[n]) throw Error(`no scene "${n}". There are: ${Object.keys(scenes).join(', ')}`);

// The page draws its own covers, in a browser without a window: what Horizon shows until Wallpaper Engine has read the page.
const browser = ['ProgramFiles', 'ProgramFiles(x86)', 'LOCALAPPDATA'].filter(v => process.env[v])
  .flatMap(v => ['Google/Chrome/Application/chrome.exe', 'Microsoft/Edge/Application/msedge.exe'].map(p => join(process.env[v], p))).find(existsSync);
if (!browser) console.warn('no covers: Edge or Chrome is needed for them');
function cover(out, display, t) {
  const tmp = mkdtempSync(join(tmpdir(), 'horizon-cover-'));
  try {
    const page = join(tmp, 'cover.html');
    writeFileSync(page, readFileSync(join(out, 'index.html'), 'utf8')
      .replace('<head>', `<head><base href="${pathToFileURL(out).href}/"><script>innerWidth = 1920; innerHeight = 1080; devicePixelRatio = 1;</script>`)
      .replace('</body>', `<script>(${paint})(${t})</script></body>`));
    const r = spawnSync(browser, ['--headless=new', '--no-first-run', '--allow-file-access-from-files', '--window-size=1920,1080', '--virtual-time-budget=60000', `--user-data-dir=${join(tmp, 'profile')}`, '--dump-dom', `${pathToFileURL(page).href}?display=${display}&still=1`], { encoding: 'utf8', maxBuffer: 1 << 28, timeout: 180000 });
    const found = /@@(\{.*?\})@@/s.exec(r.stdout ?? '');
    if (!found) throw Error('the browser painted nothing');
    const p = JSON.parse(found[1]);
    writeFileSync(join(out, `cover-${display}.jpg`), Buffer.from(p.picture, 'base64'));
    return p;
  } finally {
    try { rmSync(tmp, { recursive: true, force: true, maxRetries: 10, retryDelay: 200 }); } catch {}
  }
}
// Runs in the browser. Nobody knows when the cover will be needed, so without a time it finds the moment that is the
// most like all others: the picture then only seems to begin to move. No shooting star is on it (`meteor` in engine.js).
async function paint(t) {
  // The engine lets go of its data once the last picture of a series is there too.
  while (!window.READY || window.DATA || window.DATA_LEFT || window.DATA_TWO) await new Promise(ok => setTimeout(ok, 50));
  const c = document.getElementById('c'), small = document.createElement('canvas'), g = small.getContext('2d', { willReadFrequently: true });
  small.width = 96; small.height = 54; g.imageSmoothingQuality = 'high';
  const look = t => { window.step(t); g.drawImage(c, 0, 0, 96, 54); return g.getImageData(0, 0, 96, 54).data; };
  const calm = t => [[5, 0], [9, .37]].every(([T, a]) => (t / T + a) % 1 * T > 1.3);
  const times = [];
  for (let k = 0; times.length < 120; k++) { const x = (k * 0.6180339887 % 1) * 14400; if (calm(x)) times.push(x); }
  const all = times.map(look), n = all[0].length, mean = new Float32Array(n);
  for (const p of all) for (let i = 0; i < n; i++) mean[i] += p[i] / all.length;
  const far = p => { let d = 0; for (let i = 0; i < n; i++) d += Math.abs(p[i] - mean[i]); return d; };
  t ??= times[all.map(far).reduce((best, d, i, a) => d < a[best] ? i : best, 0)];
  const mine = look(t), away = all.map(p => p.reduce((d, v, i) => d + Math.abs(v - mine[i]), 0) / n).sort((a, b) => a - b);
  document.body.textContent = '@@' + JSON.stringify({ t, usual: away[60], most: away[119], picture: c.toDataURL('image/jpeg', 0.92).split(',')[1] }) + '@@';
}

const slider = (order, text, value, min, max) => ({ order, text, type: 'slider', value, min, max, fraction: false });
for (const [name, s] of Object.entries(scenes)) {
  if (only.length && !only.includes(name)) continue;
  const out = join(root, 'ready', `horizon-${name}`);
  rmSync(out, { recursive: true, force: true });
  mkdirSync(out, { recursive: true });
  copyFileSync(join(root, 'src/engine.js'), join(out, 'engine.js'));
  copyFileSync(join(root, 'src/data', `${name}.js`), join(out, 'data.js'));
  for (const part of ['left', 'two']) copyFileSync(join(root, 'src/data', `${name}-${part}.js`), join(out, `data-${part}.js`));
  copyFileSync(join(root, 'src/scenes', `${name}.js`), join(out, 'scene.js'));
  // If the graphics card cannot do it, the still picture is shown instead of nothing.
  writeFileSync(join(out, 'index.html'), `<!DOCTYPE html>
<html><head><meta charset="utf-8"><title>${s.title}</title><style>
html,body{margin:0;height:100%;background:#000;overflow:hidden}
canvas{display:block;width:100vw;height:100vh}
.fallback canvas{display:none}
.fallback{background:#000 url(preview.jpg) center/cover}
</style></head><body><canvas id="c"></canvas><script src="scene.js"></script><script src="engine.js"></script></body></html>
`);
  const rgb = [1, 3, 5].map(i => (parseInt(s.theme.accent.slice(i, i + 2), 16) / 255).toFixed(4)).join(' ');
  writeFileSync(join(out, 'project.json'), JSON.stringify({
    title: s.title, type: 'web', file: 'index.html', preview: 'preview.jpg', contentrating: 'Everyone', tags: ['Space', 'Abstract'], visibility: 'private',
    general: { properties: {
      schemecolor: { order: 0, text: 'ui_browse_properties_scheme_color', type: 'color', value: rgb },
      speed: slider(1, 'Speed %', 100, 0, 300),
      brightness: slider(2, 'Brightness %', 100, 30, 150),
      parallax: slider(3, 'Follow the pointer %', 100, 0, 200),
      display: { order: 5, text: 'Display', type: 'combo', value: 'auto', options: [
        { label: 'Automatic', value: 'auto' }, { label: 'Main', value: 'main' }, { label: 'Left laptop', value: 'left' }, { label: 'Single', value: 'single' }] },
      quality: { order: 4, text: 'Sharpness', type: 'combo', value: '1', options: [
        { label: 'Full: every pixel of the screen', value: '1' }, { label: 'Two thirds', value: '0.67' }, { label: 'Half', value: '0.5' }] },
    } },
  }, null, 2) + '\n');
  // For the fork: exact colours, instead of a guess from a picture of the screen, and the set it belongs to. See the README.
  writeFileSync(join(out, 'vitral.json'), JSON.stringify({ ...s.theme, set: s.set, mood: s.mood }, null, 2) + '\n');
  const pic = join(root, 'previews', `${name}.jpg`);
  if (existsSync(pic)) copyFileSync(pic, join(out, 'preview.jpg'));
  else console.warn(`${name}: previews/${name}.jpg is missing, and Vitral hides wallpapers without one`);
  if (browser) try {
    const main = cover(out, 'main', null), left = cover(out, 'left', main.t); cover(out, 'single', main.t);
    // How much of the light changes, of 255, when it begins to move.
    console.log(`  covers at ${main.t.toFixed(1)} s: ${[main, left].map(c => `usually ${c.usual.toFixed(1)}, at most ${c.most.toFixed(1)}`).join('; left ')}`);
  } catch (e) { console.warn(`${name}: no covers: ${e.message}`); }
  console.log(`ready/horizon-${name}`);
}
