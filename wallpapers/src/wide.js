// One wide picture over all displays, in millimetres. Each display runs its own copy of this page and shows its part.
'use strict';
(() => {
const { desk, name, picture, theme } = window.WIDE;
const q = new URLSearchParams(location.search);
const user = { display: q.get('display') || 'auto', align: q.get('align') || 'desk', reveal: q.has('reveal') ? q.get('reveal') !== '0' : desk.reveal };
const LENGTH = 2600, STEP = 3000, EDGE = 0.18; // ms, ms, part of the whole width
document.body.style.background = theme.surface;

function places() {
  const align = user.align === 'desk' ? desk.align : user.align, plain = align === 'windows';
  const size = desk.displays.map(d => plain ? d.pixels : d.mm);
  const h = Math.max(...size.map(s => s[1]));
  let x = 0;
  const all = desk.displays.map((d, i) => {
    const free = h - size[i][1];
    const p = { id: d.id, x, y: align === 'bottom' ? free : align === 'center' ? free / 2 : 0, w: size[i][0], h: size[i][1] };
    x += p.w + (plain ? 0 : desk.gap);
    return p;
  });
  return { all, w: x - (plain ? 0 : desk.gap), h };
}

if (user.display === 'all') return whole();

// Windows gives positions in pixels, a page sees them divided by the scaling.
function mine() {
  const set = desk.displays.findIndex(d => d.id === user.display);
  if (set >= 0) return set;
  const far = desk.displays.map(d => Math.abs((screen.availLeft ?? screenX) - d.x / d.scale));
  return far.indexOf(Math.min(...far));
}

const img = new Image();
img.style.visibility = 'hidden';
document.body.append(img);
let ready = false, paused = false, cover = null;

function layout() {
  const { all, w, h } = places(), me = all[mine()];
  const sx = innerWidth / me.w, sy = innerHeight / me.h;
  const s = Math.max(w / img.naturalWidth, h / img.naturalHeight), iw = img.naturalWidth * s, ih = img.naturalHeight * s;
  Object.assign(img.style, { left: ((w - iw) / 2 - me.x) * sx + 'px', top: ((h - ih) / 2 - me.y) * sy + 'px', width: iw * sx + 'px', height: ih * sy + 'px' });
  return { me, w, sx, edge: w * EDGE };
}

// Both pages start at the same tick of the clock. One that comes too late joins the other, if it can see its note.
function start() {
  const now = Date.now(), key = 'horizon-wide-' + name;
  try {
    const other = +localStorage.getItem(key);
    if (other + LENGTH > now && other < now + 2 * STEP) return other;
  } catch {}
  const at = Math.ceil((now + 100) / STEP) * STEP;
  try { localStorage.setItem(key, at); } catch {}
  return at;
}

function settle() {
  if (cover) { cover.remove(); cover = null; }
}

function reveal() {
  const { me, w, sx, edge } = layout();
  const at = start();
  const box = document.createElement('div'), e = Math.ceil(edge * sx);
  box.className = 'cover';
  box.style.width = Math.ceil((w + edge) * sx) + 'px';
  box.innerHTML = `<i style="left:${e - 1}px;right:0;background:${theme.surface}"></i>`
    + `<i style="left:0;width:${e}px;background:linear-gradient(90deg,${theme.surface}00,${theme.surface} 92%)"></i>`
    + `<i style="left:0;width:${e}px;background:linear-gradient(90deg,${theme.accent}00 5%,${theme.accent}28 32%,${theme.accent}80 52%,#ffffffa8 62%,${theme.accent}80 70%,${theme.accent}28 84%,${theme.accent}00)"></i>`;
  document.body.append(cover = box);
  const to = x => `translateX(${(x - me.x) * sx}px)`;
  const a = box.animate([{ transform: to(-edge) }, { transform: to(w) }], { duration: LENGTH, easing: 'cubic-bezier(.45,0,.3,1)', fill: 'both' });
  // Set by hand, or it would begin with the first picture drawn, which is not at the same time in both.
  a.startTime = performance.now() + at - Date.now();
  a.onfinish = settle;
}

let asked;
const settings = new Promise(done => { asked = done; });
window.wallpaperPropertyListener = {
  applyUserProperties(p) {
    if (p.display) user.display = p.display.value;
    if (p.align) user.align = p.align.value;
    if (p.reveal) user.reveal = p.reveal.value;
    asked();
    if (ready) { settle(); layout(); }
  },
  setPaused(v) { paused = v; if (v) settle(); },
};
addEventListener('resize', () => { if (ready) { settle(); layout(); } });

img.src = picture;
Promise.all([img.decode(), Promise.race([settings, new Promise(r => setTimeout(r, 500))])]).then(() => {
  ready = true;
  layout();
  if (user.reveal && !paused) reveal();
  img.style.visibility = '';
});

// ?display=all in a browser: the whole desk, small, to see what lies in the gap and what is cut.
function whole() {
  const { all, w, h } = places(), s = Math.min(innerWidth / w, innerHeight / h) * 0.94;
  for (const p of all) {
    const f = document.createElement('iframe');
    const at = new URLSearchParams(q);
    at.set('display', p.id);
    f.src = '?' + at;
    Object.assign(f.style, { left: (innerWidth - w * s) / 2 + p.x * s + 'px', top: (innerHeight - h * s) / 2 + p.y * s + 'px', width: p.w * s + 'px', height: p.h * s + 'px' });
    document.body.append(f);
  }
  document.body.style.background = '#333';
}
})();
