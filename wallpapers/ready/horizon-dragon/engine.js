// The player: shows pictures that were painted beforehand (see bake/) and moves what is in them. One pass over the
// screen with a handful of texture reads, no simulation. A scene (src/scenes/*.js) sets window.SCENE and brings
// `vec3 scene(vec2 uv, vec2 s)`; its pictures come from data.js as text, because a page opened from a file may not
// give picture files to the graphics card.
(() => {
'use strict';
// Two displays that show one scene, as they stand on the desk, in millimetres. Everything is measured in half the height
// of the main one (`unit`), with 0, 0 in its middle, so that things have the same real size on both.
const DESK = {
  main: { w: 597, h: 336 },
  left: { w: 344, h: 194, gap: 20, below: 0 }, // gap: between the two pictures; below: how far its lower edge is under the main one's
};
const LOOP = 14400; // seconds: the scene time starts again after this, and everything that turns or swings fits into it
const unit = DESK.main.h / 2, ASPECT = 16 / 9, ZOOM = 1.03;
const VIEW = {
  main: { half: [DESK.main.w / 2 / unit, 1], centre: [0, 0] },
  left: { half: [DESK.left.w / 2 / unit, DESK.left.h / 2 / unit], centre: [-(DESK.main.w / 2 + DESK.left.gap + DESK.left.w / 2) / unit, (DESK.left.h / 2 - DESK.left.below) / unit - 1] },
};
// The part of the scene that the laptop's pictures were painted for, with a margin (bake/bake.py): half size, centre.
const PAINTED = { main: [ASPECT, 1, 0, 0], left: [1.0240, 0.5906, -2.8346, -0.4103] };
const WHOLE = [(VIEW.main.half[0] - VIEW.left.centre[0] + VIEW.left.half[0]) / 2, (VIEW.main.half[0] + VIEW.left.centre[0] - VIEW.left.half[0]) / 2];
const S = Object.assign({ drift: 1 }, window.SCENE);
let mode = 'single', V = S, D = {};
const q = new URLSearchParams(location.search);
const user = { speed: 1, scale: +(q.get('scale') || 1), brightness: 1, parallax: 1 };
let fpsLimit = +(q.get('fps') || 30), paused = false;
const canvas = document.getElementById('c');
const giveUp = why => { document.body.classList.add('fallback'); console.error('Horizon: ' + why); };
const gl = canvas.getContext('webgl2', { alpha: false, antialias: false, depth: false, stencil: false, powerPreference: 'low-power', preserveDrawingBuffer: q.has('still') });
if (!gl) return giveUp('no WebGL2');

const VS = `#version 300 es
out vec2 v; void main(){ v=vec2((gl_VertexID<<1)&2,gl_VertexID&2); gl_Position=vec4(v*2.-1.,0.,1.); }`;
const source = () => `#version 300 es
precision highp float; in vec2 v; out vec4 o; uniform float time,bright,frame,mixAt; uniform vec2 halfs,centre,sway,sky_,glide;
${Object.keys(D).filter(k => !/\d$/.test(k)).map(k => `uniform sampler2D ${k};\n#define HAS_${k} 1\n`).join('')}${V.series ? 'uniform sampler2D now,next;' : ''}
#define ASPECT ${ASPECT.toFixed(6)}
#define W(a) (floor((a)*${(LOOP / 2 / Math.PI).toFixed(4)}+.5)/${(LOOP / 2 / Math.PI).toFixed(4)}) // the nearest speed of a swing that fits the loop
// TWO: one scene on two displays. LEFT: this is the laptop.
#define TWO ${mode === 'single' ? 0 : 1}
#define LEFT ${mode === 'left' ? 1 : 0}
float hash(vec2 p){ vec3 q=fract(vec3(p.xyx)*.1031); q+=dot(q,q.yzx+33.33); return fract((q.x+q.y)*q.z); }
float soft(vec2 p){ vec2 i=floor(p),f=clamp(p-i,0.,1.); // not fract(p): that may round the other way, and show as a line
  f=f*f*(3.-2.*f); return mix(mix(hash(i),hash(i+vec2(1,0)),f.x),mix(hash(i+vec2(0,1)),hash(i+vec2(1,1)),f.x),f.y); }
// A picture of stars, each of them flickering in its own time. Only what stands out from its surroundings flickers.
vec3 flicker(vec3 c,vec3 around,vec2 p){ vec3 more=max(c-around,0.); if(more.r+more.g+more.b<.02) return c;
  float n=soft(p+vec2(time*1.5,-time*.8)); return min(c,around)+more*(.10+4.4*n*n*n+1.1*n*n); }
vec3 stars(sampler2D t,vec2 uv,vec2 s){ return flicker(texture(t,uv).rgb,textureLod(t,uv,4.).rgb*1.25,s*37.); }
// The same, drifting for ever: two copies take turns, each starting anew while unseen. go: how far in 40 seconds.
vec3 sliding(sampler2D t,vec2 uv,vec2 s,vec2 go){ float x=fract(time/40.), y=fract(x+.5); return mix(stars(t,uv-go*(x-.5)*glide,s),stars(t,uv-go*(y-.5)*glide,s+3.),abs(2.*x-1.)); }
// Dust close by: small lights that drift past, brighten and go out.
float motes(vec2 s,vec2 go){ float r=0.; for(int k=0;k<2;k++){ float n=k==0?6.:10.5; vec2 p=(s-go*time*(k==0?1.:.55))*n, i=floor(p), f=fract(p)-.5; float h=hash(i+float(k)*31.); if(h>.62) continue;
    vec2 at=(vec2(hash(i+7.),hash(i+13.))-.5)*.62; float d=length(f-at)/n, w=k==0?.0026:.0019, b=.5+.5*sin(time*W(.4+h*2.6)+h*90.); r+=b*b*(exp(-d*d/(w*w))+.10*exp(-d*170.))*(.35+.65*hash(i+3.)); } return r; }
// A shooting star now and then. It comes from the time alone, so both displays draw the same one, also across the gap.
float meteor(vec2 s){ float r=0.; for(int k=0;k<2;k++){ float T=k==0?5.:9., q=time/T+float(k)*.37, i=floor(q), a=fract(q)*T; if(a>1.15) continue; float h=hash(vec2(i,k*17+3)), g=hash(vec2(i,k*17+9)), l=hash(vec2(i,k*17+5));
    vec2 dir=normalize(vec2(h<.5?1.:-1.,-.16-.34*g)), p=vec2(TWO==1?mix(-3.7,1.4,l):mix(-1.5,1.5,l),mix(-.05,.95,g))-dir*.5+dir*a*(1.1+.7*l), d=s-p; float t=-dot(d,dir), b=abs(d.x*dir.y-d.y*dir.x), L=.22+.25*g;
    if(t>-.01&&t<L&&b<.03){ float f=1.-max(t,0.)/L; r+=f*f*exp(-b*b/(6e-6*(.3+f)))*smoothstep(0.,.12,a)*smoothstep(1.15,.55,a); } } return r; }
mat2 rot(float a){ float c=cos(a),s=sin(a); return mat2(c,-s,s,c); }
vec3 over(vec3 a,vec3 b){ return 1.-(1.-a)*(1.-b); }
// Two pictures mixed as light and not as paint, or bright threads would turn grey halfway.
vec3 blend(vec3 a,vec3 b,float k){ a/=1.10-a; b/=1.10-b; vec3 g=mix(a,b,k); return g*1.10/(1.+g); }
// Dimmed light turns redder, or keeps the colour given as last, and never grey.
vec3 dim(vec3 c,float k,vec3 last){ return k<1.?pow(max(c,1e-4),1.+(1.-k)*(1.-last)*1.6)*mix(1.,k,.5):min(c*k,1.); }
// The stream that joins the two displays: a strip of gas laid along a curve. Both pages work it out from the same formula.
#if ${S.link ? 'TWO' : 0}
const vec4 LINK=vec4(${(S.link?.from || [0, 0]).concat(S.link?.to || [1, 1]).map(n => n.toFixed(4)).join()}); const vec4 LINK2=vec4(${[...(S.link?.slopes || [0, 0]), ...(S.link?.width || [.1, .1])].map(n => n.toFixed(4)).join()});
vec3 stream(vec2 s){
  float L=LINK.z-LINK.x, x=(s.x-LINK.x)/L; if(x<0.||x>1.) return vec3(0.);
  float x2=x*x,x3=x2*x, y=(2.*x3-3.*x2+1.)*LINK.y+(x3-2.*x2+x)*L*LINK2.x+(3.*x2-2.*x3)*LINK.w+(x3-x2)*L*LINK2.y;
  float v=(s.y-y)/mix(LINK2.z,LINK2.w,x2*(3.-2.*x)); if(abs(v)>1.) return vec3(0.);
  float u=(s.x-LINK.x)*${(S.link?.repeat || .5).toFixed(4)}-time*${(Math.round((S.link?.speed || .01) * LOOP) / LOOP).toFixed(8)};
  // The seam where u starts again must not be seen by the card, or it would blur a line there.
  vec2 a=vec2(dFdx(s.x)*${(S.link?.repeat || .5).toFixed(4)},0.), b=vec2(0.,dFdy(v)*.5); return textureGrad(strip,vec2(fract(u),v*.5+.5),a,b).rgb*smoothstep(0.,.10,x)*smoothstep(1.,${(S.link?.fade || .72).toFixed(3)},x)*${(S.link?.light || 1).toFixed(3)}; }
#endif
#if ${S.second ? 'LEFT' : 0}
const vec3 AT=vec3(${(S.second?.at || [-2.9, -.4]).concat(S.second?.size || .30).map(n => n.toFixed(4)).join()});
vec3 second(vec3 c,vec2 s){ vec2 p=(s-AT.xy)/AT.z; if(max(abs(p.x),abs(p.y))>=1.) return c; ${S.second?.solid ? 'float w=fwidth(p.y); c*=smoothstep(.55-w,.55+w,length(p));' : ''} return over(c,texture(thing,p*.5+.5).rgb); }
#endif
${V.glsl}
${GRID}
void main(){ vec2 n=v*2.-1., real=n*halfs+centre, s=real/${ZOOM.toFixed(3)}+sway, uv=(s-sky_)*glide+.5;
  vec3 c=scene(uv,s)*bright;
#if TWO
  // One vignette over both displays, and a little shade where the interface is: below, above and at the far right.
  vec2 e=vec2((real.x-(${WHOLE[1].toFixed(4)}))/${WHOLE[0].toFixed(4)},real.y)*.5; c*=1.-dot(e,e)*.42;
  c*=1.-.42*smoothstep(-.70,-1.,real.y)-.30*smoothstep(.70,1.,real.y); c*=1.-.35*smoothstep(1.45,1.78,real.x);
#else
  vec2 e=v-.5; c*=1.-dot(e,e)*.42; c*=mix(.80,1.,smoothstep(0.,.10,1.-v.y));
#endif
  o=vec4(grid(c,real)+(hash(gl_FragCoord.xy+frame)-.5)/170.,1.); }`;
// ?grid=1: millimetres on the desk, and one straight line across both displays.
const GRID = q.has('grid') ? `vec3 grid(vec3 c,vec2 r){ vec2 m=r*${unit.toFixed(3)}, w=fwidth(m), a=abs(fract(m/10.+.5)-.5)*10., b=abs(fract(m/50.+.5)-.5)*50.;
  c=mix(c,vec3(.35),.35*max(step(a.x,w.x*.5),step(a.y,w.y*.5))); c=mix(c,vec3(.9),.6*max(step(b.x,w.x*.6),step(b.y,w.y*.6))); return mix(c,vec3(1.,.1,.3),step(abs(m.y-(.22*m.x+36.)),1.)); }` : 'vec3 grid(vec3 c,vec2 r){ return c; }';

function program() {
  const p = gl.createProgram();
  for (const [k, s] of [[gl.VERTEX_SHADER, VS], [gl.FRAGMENT_SHADER, source()]]) {
    const sh = gl.createShader(k); gl.shaderSource(sh, s); gl.compileShader(sh);
    if (!gl.getShaderParameter(sh, gl.COMPILE_STATUS)) throw Error(gl.getShaderInfoLog(sh));
    gl.attachShader(p, sh);
  }
  gl.linkProgram(p);
  if (!gl.getProgramParameter(p, gl.LINK_STATUS)) throw Error(gl.getProgramInfoLog(p));
  return p;
}
const params = (wrap, mip) => {
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, wrap); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, wrap);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, gl.LINEAR); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, mip ? gl.LINEAR_MIPMAP_LINEAR : gl.LINEAR);
};
function load(name) {
  const d = D[name], t = gl.createTexture();
  if (typeof d !== 'string') { // a map: small, and with fine steps
    const b = Uint8Array.from(atob(d.half), c => c.charCodeAt(0));
    gl.bindTexture(gl.TEXTURE_2D, t); gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA16F, d.w, d.h, 0, gl.RGBA, gl.HALF_FLOAT, new Uint16Array(b.buffer)); params(gl.CLAMP_TO_EDGE, false);
    return Promise.resolve([name, t]);
  }
  return new Promise((ok, no) => {
    const i = new Image(); i.onerror = () => no(Error('picture ' + name));
    i.onload = () => { gl.bindTexture(gl.TEXTURE_2D, t); gl.pixelStorei(gl.UNPACK_FLIP_Y_WEBGL, true); gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGB8, gl.RGB, gl.UNSIGNED_BYTE, i); gl.pixelStorei(gl.UNPACK_FLIP_Y_WEBGL, false); gl.generateMipmap(gl.TEXTURE_2D); params(gl.MIRRORED_REPEAT, true); ok([name, t]); };
    i.src = d;
  });
}
let P, tex = {}, at = {}, unit_ = {};
const script = src => new Promise((ok, no) => { const s = document.createElement('script'); s.src = src; s.onload = ok; s.onerror = () => no(Error(src)); document.head.append(s); });
// Each display only loads the pictures it needs: data.js, data-left.js, and data-two.js with what both share.
async function data(m) {
  if (m === 'left') { if (!window.DATA_LEFT) await script('data-left.js'); } else if (!window.DATA) await script('data.js');
  if (m !== 'single' && !window.DATA_TWO) await script('data-two.js');
  const d = { ...(m === 'left' ? window.DATA_LEFT : window.DATA), ...(m === 'single' ? {} : window.DATA_TWO) };
  if (m !== 'left') delete d.thing;
  for (const k of (m === 'left' && S.left?.share) || []) { if (!window.DATA) await script('data.js'); d[k] = window.DATA[k]; }
  return d;
}
let turn = 0, asked = ''; // asked: what is shown or being read
async function setup(m) {
  asked = m; const mine = ++turn, d = await data(m); if (mine !== turn) return false;
  ready = false; for (const t of Object.values(tex)) gl.deleteTexture(t); if (P) gl.deleteProgram(P);
  mode = m; V = m === 'left' ? { ...S, series: null, ...S.left } : S; D = d; at = {}; unit_ = {};
  P = program(); gl.useProgram(P); gl.bindVertexArray(gl.createVertexArray());
  for (let i = 0, n = gl.getProgramParameter(P, gl.ACTIVE_UNIFORMS); i < n; i++) { const u = gl.getActiveUniform(P, i).name; at[u] = gl.getUniformLocation(P, u); }
  // Of a series only the two pictures of this moment are waited for. The others come while it already moves.
  const [name, n, every] = V.series || ['', 1, 1], first = Math.floor(clock() / every) % n, later = Object.keys(D).filter(k => V.series && /\d$/.test(k) && k !== name + first && k !== name + (first + 1) % n);
  later.sort((a, b) => (a.match(/\d+$/) - first + n) % n - (b.match(/\d+$/) - first + n) % n);
  const all = Object.fromEntries(await Promise.all(Object.keys(D).filter(k => !later.includes(k)).map(load))); if (mine !== turn) { for (const t of Object.values(all)) gl.deleteTexture(t); return false; }
  tex = all; let k = 0;
  for (const n of [...Object.keys(tex).filter(n => !/\d$/.test(n)), 'now', 'next']) if (at[n]) { gl.uniform1i(at[n], k); if (tex[n]) { gl.activeTexture(gl.TEXTURE0 + k); gl.bindTexture(gl.TEXTURE_2D, tex[n]); } unit_[n] = k++; }
  ready = dirty = true;
  (async () => { for (const k of later) { const t = (await load(k))[1]; if (mine !== turn) return gl.deleteTexture(t); tex[k] = t; }
    if (mine === turn) window.DATA = window.DATA_LEFT = window.DATA_TWO = undefined; })().catch(e => console.error('Horizon: ' + e.message)); // they are on the graphics card now
  return true;
}
function resize() {
  const d = (window.devicePixelRatio || 1) * user.scale;
  canvas.width = Math.max(1, Math.round(innerWidth * d)); canvas.height = Math.max(1, Math.round(innerHeight * d)); gl.viewport(0, 0, canvas.width, canvas.height);
}
const pointer = { x: 0, y: 0, sx: 0, sy: 0 };
addEventListener('mousemove', e => { pointer.x = e.clientX / innerWidth - 0.5; pointer.y = 0.5 - e.clientY / innerHeight; });
let count = 0;
function frame(t, dt) {
  const e = 1 - Math.exp(-dt * 1.6); pointer.sx += (pointer.x - pointer.sx) * e; pointer.sy += (pointer.y - pointer.sy) * e;
  const a = canvas.width / canvas.height, m = S.drift * 0.009, two = mode !== 'single', w = x => Math.round(x * LOOP / 2 / Math.PI) * 2 * Math.PI / LOOP;
  const view = two ? VIEW[mode] : { half: a > ASPECT ? [ASPECT, ASPECT / a] : [a, 1], centre: [0, 0] }, p = PAINTED[mode === 'left' ? 'left' : 'main'];
  gl.uniform2fv(at.halfs, view.half); gl.uniform2fv(at.centre, view.centre); gl.uniform2f(at.sky_, p[2], p[3]); gl.uniform2f(at.glide, 0.5 / p[0], 0.5 / p[1]);
  // Only one of two pages knows where the pointer is, so on two displays nothing follows it.
  const f = two ? 0 : user.parallax;
  gl.uniform2f(at.sway, (Math.sin(t * w(0.05)) * m + pointer.sx * 0.024 * f) * ASPECT, Math.sin(t * w(0.037) + 1) * m + pointer.sy * 0.024 * f);
  gl.uniform1f(at.time, t); gl.uniform1f(at.bright, user.brightness); gl.uniform1f(at.frame, count++ % 61);
  if (V.series) {
    const [name, n, every] = V.series, x = t / every, k = Math.floor(x) % n;
    const is = i => tex[name + i % n] || tex[Object.keys(tex).find(t => t.startsWith(name) && /\d$/.test(t))];
    gl.activeTexture(gl.TEXTURE0 + unit_.now); gl.bindTexture(gl.TEXTURE_2D, is(k));
    gl.activeTexture(gl.TEXTURE0 + unit_.next); gl.bindTexture(gl.TEXTURE_2D, is(k + 1)); gl.uniform1f(at.mixAt, x - Math.floor(x));
  }
  gl.drawArrays(gl.TRIANGLES, 0, 3);
}
// The time comes from the clock, so that two pages that know nothing of each other show the same moment.
const clock = () => (Date.now() / 1000 * user.speed) % LOOP;
let last = 0, due = 0, dirty = true, ready = false;
function loop(now) {
  requestAnimationFrame(loop);
  if (paused || !ready || document.hidden || gl.isContextLost()) { last = now; return; }
  if (now < due - 1) return;
  due = Math.max(due + 1000 / Math.max(5, fpsLimit), now);
  if (dirty) { dirty = false; resize(); }
  const dt = Math.min(0.1, (now - last) / 1000); last = now; frame(clock(), dt);
}
// Where is this page? Windows counts from the main display, so anything left of it is below 0. If the browser says
// nothing of use, it is the main one of two.
function guess() {
  // Wallpaper Engine opens the page of the main display at the left edge of all of them, so screenX is wrong there.
  const x = Number.isFinite(screen.availLeft) ? screen.availLeft : window.screenX;
  if (x < 0) return 'left';
  // Pages opened from a file are not told whether there is another display.
  return screen.isExtended === false ? 'single' : 'main';
}
let wanted = q.get('display') || 'auto';
const open_ = () => { clearTimeout(waiting); const m = wanted === 'auto' ? guess() : wanted; if (m !== asked) return setup(m).catch(e => giveUp(e.message)); };
// Wallpaper Engine tells the page about the user's settings through this object.
window.wallpaperPropertyListener = {
  applyUserProperties(p) {
    for (const k of ['speed', 'brightness', 'parallax']) if (p[k]) user[k] = +p[k].value / 100;
    if (p.quality) { user.scale = +p.quality.value; dirty = true; }
    if (p.display) { wanted = p.display.value; open_(); }
  },
  applyGeneralProperties(p) { if (p.fps) fpsLimit = p.fps; },
  setPaused(x) { paused = x; },
};
addEventListener('resize', () => { dirty = true; });
canvas.addEventListener('webglcontextlost', e => { e.preventDefault(); ready = false; });
canvas.addEventListener('webglcontextrestored', () => { P = null; tex = {}; asked = ''; open_(); });
// The settings come a moment after the page. Without them (in a browser) it begins by itself.
const waiting = setTimeout(async () => {
  await open_();
  if (q.has('still') && P) { resize(); window.step = (s, dt = 0) => frame(s, dt); frame(+(q.get('t') || 6), 0); window.READY = true; }
}, q.has('still') || q.has('display') ? 0 : 400);
if (!q.has('still')) requestAnimationFrame(loop);
})();
