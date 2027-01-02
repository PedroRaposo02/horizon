// One wide picture for all displays: node wide.mjs [name ...]
// wide/<name>.png or .jpg + desk.json + src/wide.js  ->  ready/horizon-<name>-wide/
// Colours and title come from the picture and its name. wide/<name>.json changes them: { "title", "accent", "second", "surface" }
// and says where it belongs: "set" is space, seasons or other, and for the seasons "mood" is spring, summer, autumn or winter.
import { readFileSync, writeFileSync, mkdirSync, mkdtempSync, copyFileSync, rmSync, existsSync, readdirSync } from 'node:fs';
import { spawnSync } from 'node:child_process';
import { tmpdir } from 'node:os';
import { dirname, join, extname } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const root = dirname(fileURLToPath(import.meta.url)), from = join(root, 'wide');
mkdirSync(from, { recursive: true });
const desk = JSON.parse(readFileSync(join(root, 'desk.json'), 'utf8'));
const ALIGN = ['bottom', 'top', 'center', 'windows'];
if (!ALIGN.includes(desk.align)) throw Error(`desk.json: align is one of ${ALIGN.join(', ')}`);
const pictures = Object.fromEntries(readdirSync(from).filter(f => /^[a-z0-9-]+\.(png|jpe?g)$/.test(f)).map(f => [f.slice(0, -extname(f).length), f]));
const names = process.argv.length > 2 ? process.argv.slice(2) : Object.keys(pictures);
if (!names.length) throw Error(`no pictures in ${from}. Names: small letters, numbers and "-", as .png or .jpg`);
for (const n of names) if (!pictures[n]) throw Error(`no ${n}.png or ${n}.jpg in ${from}. Names: small letters, numbers and "-"`);

// Node cannot read pictures. A browser without a window does it.
const browser = ['ProgramFiles', 'ProgramFiles(x86)', 'LOCALAPPDATA'].filter(v => process.env[v])
  .flatMap(v => ['Microsoft/Edge/Application/msedge.exe', 'Google/Chrome/Application/chrome.exe'].map(p => join(process.env[v], p))).find(existsSync);
if (!browser) throw Error('Edge or Chrome is needed to read the picture');

function read(file) {
  const tmp = mkdtempSync(join(tmpdir(), 'horizon-wide-'));
  try {
    const page = join(tmp, 'read.html');
    writeFileSync(page, `<!DOCTYPE html><meta charset="utf-8"><img src="${pathToFileURL(file)}" onload="document.body.textContent = '@@' + JSON.stringify((${look})(this)) + '@@'">`);
    const r = spawnSync(browser, ['--headless=new', '--disable-gpu', '--no-first-run', '--allow-file-access-from-files', '--virtual-time-budget=20000', `--user-data-dir=${join(tmp, 'profile')}`, '--dump-dom', pathToFileURL(page).href], { encoding: 'utf8', maxBuffer: 1 << 26, timeout: 90000 });
    const found = /@@(\{.*?\})@@<\/body>/s.exec(r.stdout ?? '');
    if (!found) throw Error(`the browser could not read ${file}`);
    return JSON.parse(found[1]);
  } finally {
    try { rmSync(tmp, { recursive: true, force: true, maxRetries: 10, retryDelay: 200 }); } catch {}
  }
}

// Runs in the browser.
function look(img) {
  const c = document.createElement('canvas'), g = c.getContext('2d');
  const w = img.naturalWidth, h = img.naturalHeight, side = Math.min(w, h);
  g.imageSmoothingQuality = 'high';
  c.width = c.height = 512;
  g.drawImage(img, (w - side) / 2, (h - side) / 2, side, side, 0, 0, 512, 512);
  const preview = c.toDataURL('image/jpeg', 0.88).split(',')[1];
  c.width = 200; c.height = 70;
  g.drawImage(img, 0, 0, 200, 70);
  const px = g.getImageData(0, 0, 200, 70).data;
  const bins = Array.from({ length: 24 }, () => ({ n: 0, x: 0, y: 0, s: 0 }));
  for (let i = 0; i < px.length; i += 4) {
    const [r, gr, b] = [px[i] / 255, px[i + 1] / 255, px[i + 2] / 255];
    const max = Math.max(r, gr, b), d = max - Math.min(r, gr, b);
    if (d < 0.04) continue;
    const hue = (60 * (max === r ? (gr - b) / d : max === gr ? 2 + (b - r) / d : 4 + (r - gr) / d) + 360) % 360;
    const q = bins[Math.floor(hue / 15) % 24], a = hue * Math.PI / 180, n = d * max;
    q.n += n; q.x += Math.cos(a) * n; q.y += Math.sin(a) * n; q.s += d / max * n;
  }
  const hex = (hue, s, l) => {
    const f = n => { const k = (n + hue / 30) % 12; return Math.round(255 * (l - s * Math.min(l, 1 - l) * Math.max(-1, Math.min(k - 3, 9 - k, 1)))).toString(16).padStart(2, '0'); };
    return '#' + f(0) + f(8) + f(4);
  };
  const hueOf = b => (Math.atan2(b.y, b.x) * 180 / Math.PI + 360) % 360;
  const sat = b => Math.min(0.9, Math.max(0.35, b.s / b.n));
  const [one] = [...bins].sort((a, b) => b.n - a.n);
  if (!one.n) return { w, h, preview, accent: '#c8ccd4', second: '#8f97a8', surface: '#0d0e11' };
  const away = b => Math.abs((hueOf(b) - hueOf(one) + 540) % 360 - 180);
  const [two] = bins.filter(b => b.n > one.n * 0.03 && away(b) >= 50).sort((a, b) => b.n - a.n);
  return { w, h, preview, accent: hex(hueOf(one), sat(one), 0.65), second: two ? hex(hueOf(two), sat(two) * 0.8, 0.68) : hex((hueOf(one) + 40) % 360, 0.45, 0.7), surface: hex(hueOf(one), 0.45, 0.06) };
}

const mm = [desk.displays.reduce((a, d) => a + d.mm[0], desk.gap * (desk.displays.length - 1)), Math.max(...desk.displays.map(d => d.mm[1]))];
const need = Math.max(...desk.displays.map(d => d.pixels[0] / d.mm[0])) * mm[0];

for (const name of names) {
  const file = join(from, pictures[name]), more = join(from, `${name}.json`);
  const own = existsSync(more) ? JSON.parse(readFileSync(more, 'utf8')) : {};
  const seen = read(file);
  const { accent, second, surface } = { ...seen, ...own };
  for (const c of [accent, second, surface]) if (!/^#[0-9a-f]{6}$/i.test(c)) throw Error(`${more}: "${c}" is not a colour like #f0a24c`);
  const theme = { accent, second, surface };
  for (const [key, known] of [['set', ['space', 'seasons', 'other']], ['mood', ['spring', 'summer', 'autumn', 'winter']]])
    if (own[key] !== undefined && !known.includes(own[key])) throw Error(`${more}: "${key}" is one of ${known.join(', ')}`);
  const title = own.title ?? `Horizon - ${name.split('-').map(w => w[0]?.toUpperCase() + w.slice(1)).join(' ')} (wide)`;
  const out = join(root, 'ready', `horizon-${name}-wide`), picture = 'picture' + extname(file);
  rmSync(out, { recursive: true, force: true });
  mkdirSync(out, { recursive: true });
  copyFileSync(file, join(out, picture));
  copyFileSync(join(root, 'src/wide.js'), join(out, 'wide.js'));
  writeFileSync(join(out, 'preview.jpg'), Buffer.from(seen.preview, 'base64'));
  writeFileSync(join(out, 'vitral.json'), JSON.stringify({ ...theme, set: own.set, mood: own.mood }, null, 2) + '\n');
  writeFileSync(join(out, 'desk.js'), `// Written by wide.mjs from desk.json\nwindow.WIDE = ${JSON.stringify({ name, picture, theme, desk }, null, 2)};\n`);
  writeFileSync(join(out, 'index.html'), `<!DOCTYPE html>
<html><head><meta charset="utf-8"><title>Horizon</title><style>
html,body{margin:0;height:100%;overflow:hidden}
body{position:relative;background:${surface}}
img,iframe,.cover,.cover i{position:absolute;border:0}
img{max-width:none}
.cover{top:0;left:0;height:100%;will-change:transform}
.cover i{top:0;bottom:0}
</style></head><body><script src="desk.js"></script><script src="wide.js"></script></body></html>
`);
  const rgb = [1, 3, 5].map(i => (parseInt(accent.slice(i, i + 2), 16) / 255).toFixed(4)).join(' ');
  writeFileSync(join(out, 'project.json'), JSON.stringify({
    title, type: 'web', file: 'index.html', preview: 'preview.jpg', contentrating: 'Everyone', tags: ['Space', 'Abstract'], visibility: 'private',
    general: { properties: {
      schemecolor: { order: 0, text: 'ui_browse_properties_scheme_color', type: 'color', value: rgb },
      display: { order: 1, text: 'This display is', type: 'combo', value: 'auto', options: [{ label: 'Found by itself', value: 'auto' }, ...desk.displays.map(d => ({ label: d.name, value: d.id }))] },
      align: { order: 2, text: 'What touches (the same on every display)', type: 'combo', value: 'desk', options: [
        { label: 'As in desk.json', value: 'desk' }, { label: 'Bottom corners', value: 'bottom' }, { label: 'Top corners', value: 'top' }, { label: 'Middle', value: 'center' }, { label: 'As in Windows, without real sizes', value: 'windows' }] },
      reveal: { order: 3, text: 'Appear from the left', type: 'bool', value: desk.reveal },
    } },
  }, null, 2) + '\n');
  console.log(`ready/horizon-${name}-wide   ${seen.w} x ${seen.h}   ${Object.values(theme).join(' ')}`);
  if (seen.w < need * 0.95) console.warn(`  a little soft: ${Math.round(need)} pixels wide would be sharp on every display`);
  const cut = seen.w / seen.h / (mm[0] / mm[1]);
  if (cut > 1.03 || cut < 0.97) console.warn(`  ${Math.round(100 * (1 - Math.min(cut, 1 / cut)))}% is cut off at the ${cut > 1 ? 'sides' : 'top and bottom'}: the displays together are ${(mm[0] / mm[1]).toFixed(2)} : 1`);
}
