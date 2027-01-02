// Draws the icons of Horizon from the SVG files beside it: node make.mjs [folder for a sheet to look at]
// horizon.ico and tasks.ico for Windows, ../show/logo.jpg and ../show/tasks-icon.png for the interface, and the icon of the Flow plugin.
import { readFileSync, writeFileSync, mkdtempSync, rmSync, existsSync } from 'node:fs';
import { spawnSync } from 'node:child_process';
import { tmpdir } from 'node:os';
import { dirname, join } from 'node:path';
import { fileURLToPath, pathToFileURL } from 'node:url';

const here = dirname(fileURLToPath(import.meta.url));
const browser = ['ProgramFiles', 'ProgramFiles(x86)', 'LOCALAPPDATA'].filter(v => process.env[v])
  .flatMap(v => ['Google/Chrome/Application/chrome.exe', 'Microsoft/Edge/Application/msedge.exe'].map(p => join(process.env[v], p))).find(existsSync);
const SIZES = [16, 20, 24, 32, 40, 48, 64, 128, 256], SMALL = 24;
const svg = n => 'data:image/svg+xml;base64,' + readFileSync(join(here, `${n}.svg`)).toString('base64');
const jobs = ['horizon', 'tasks'].flatMap(n => SIZES.map(s => ({ n, s, from: svg(s <= SMALL ? `${n}-small` : n) })));
jobs.push({ n: 'logo', s: 256, from: svg('horizon'), back: '#05060d', type: 'image/jpeg' }, { n: 'flow', s: 128, from: svg('horizon') });

const tmp = mkdtempSync(join(tmpdir(), 'horizon-icons-'));
let out;
try {
  const page = join(tmp, 'icons.html');
  writeFileSync(page, `<body><script>(async jobs => {
    for (const j of jobs) {
      const i = new Image(); i.src = j.from; await i.decode();
      const c = document.createElement('canvas'), g = c.getContext('2d'); c.width = c.height = j.s;
      if (j.back) { g.fillStyle = j.back; g.fillRect(0, 0, j.s, j.s); }
      g.imageSmoothingQuality = 'high'; g.drawImage(i, 0, 0, j.s, j.s);
      j.out = c.toDataURL(j.type || 'image/png', .93).split(',')[1]; delete j.from;
    }
    document.body.textContent = '@@' + JSON.stringify(jobs) + '@@';
  })(${JSON.stringify(jobs)})</script></body>`);
  const r = spawnSync(browser, ['--headless=new', '--no-first-run', '--virtual-time-budget=20000', `--user-data-dir=${join(tmp, 'profile')}`, '--dump-dom', pathToFileURL(page).href], { encoding: 'utf8', maxBuffer: 1 << 28, timeout: 60000 });
  out = JSON.parse(/@@(\[.*?\])@@/s.exec(r.stdout)[1]).map(j => ({ ...j, out: Buffer.from(j.out, 'base64') }));
} finally {
  try { rmSync(tmp, { recursive: true, force: true, maxRetries: 10, retryDelay: 200 }); } catch {}
}
const of = (n, s) => out.find(j => j.n === n && (!s || j.s === s)).out;
function ico(n) {
  const head = Buffer.alloc(6 + 16 * SIZES.length); head.writeUInt16LE(1, 2); head.writeUInt16LE(SIZES.length, 4);
  let at = head.length;
  SIZES.forEach((s, i) => {
    const p = 6 + 16 * i, len = of(n, s).length;
    head[p] = head[p + 1] = s % 256; head.writeUInt16LE(1, p + 4); head.writeUInt16LE(32, p + 6); head.writeUInt32LE(len, p + 8); head.writeUInt32LE(at, p + 12);
    at += len;
  });
  writeFileSync(join(here, `${n}.ico`), Buffer.concat([head, ...SIZES.map(s => of(n, s))]));
}
ico('horizon'); ico('tasks');
writeFileSync(join(here, '../show/logo.jpg'), of('logo'));
writeFileSync(join(here, '../show/tasks-icon.png'), of('tasks', 256));
writeFileSync(join(here, '../../../../../flow/plugin/icon.png'), of('flow'));
if (process.argv[2]) for (const j of out) writeFileSync(join(process.argv[2], `${j.n}-${j.s}.png`), j.out);
