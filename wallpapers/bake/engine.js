// The engine: draws a scene written in GLSL, smooths it over time, adds bloom and film tone. Plain WebGL2, no
// libraries, works from file://. A scene (src/scenes/*.js) sets window.SCENE and brings `vec3 scene(vec2 s, vec2 px)`.
//
// How it gets detail cheaply: the camera stands still, so every frame looks at slightly different points and is mixed
// with the ones before. That gives smooth edges and soft gas without drawing each pixel many times. Each frame only
// draws one of every four pixels (CELLS), so the picture has the full sharpness of the screen for a quarter of the work.
(() => {
'use strict';
const S = Object.assign({ soft: 1, exposure: 1, bloom: 1, params: {}, stars: 0, drift: 1, memory: 0.75, vignette: 1 }, window.SCENE);
const q = new URLSearchParams(location.search);
const user = { speed: 1, scale: +(q.get('scale') || 1), brightness: 1, parallax: 1 };
let fpsLimit = +(q.get('fps') || 30), paused = false;

const canvas = document.getElementById('c');
const gl = canvas.getContext('webgl2', { alpha: false, antialias: false, depth: false, preserveDrawingBuffer: q.has('still') });
const giveUp = why => { document.body.classList.add('fallback'); console.error('Horizon: ' + why); };
if (!gl) return giveUp('no WebGL2');
if (!gl.getExtension('EXT_color_buffer_float') && !gl.getExtension('EXT_color_buffer_half_float')) return giveUp('no float targets');

const VS = `#version 300 es
out vec2 uv; void main(){ vec2 p=vec2((gl_VertexID<<1)&2,gl_VertexID&2); uv=p; gl_Position=vec4(p*2.-1.,0.,1.); }`;
const HEAD = `#version 300 es
precision highp float; precision highp int; precision highp sampler3D; in vec2 uv;
#define PI 3.14159265
`;
// Noise that repeats in all three directions. r: clouds, g: ridges, b: other clouds, a: fine grain.
const NOISE = HEAD + `out vec4 o; uniform float z;
vec3 h(vec3 p,float s){ uvec3 q=uvec3(ivec3(p))+uvec3(s); q=q*1664525u+1013904223u; q.x+=q.y*q.z; q.y+=q.z*q.x; q.z+=q.x*q.y; q^=q>>16u; q.x+=q.y*q.z; q.y+=q.z*q.x; q.z+=q.x*q.y; return vec3(q&0xffffu)/32767.5-1.; }
float g(vec3 x,float n,float s){ vec3 i=floor(x),f=x-i,u=f*f*f*(f*(f*6.-15.)+10.); float r[8];
  for(int k=0;k<8;k++){ vec3 c=vec3(k&1,(k>>1)&1,(k>>2)&1); r[k]=dot(h(mod(i+c,n),s),f-c); }
  return mix(mix(mix(r[0],r[1],u.x),mix(r[2],r[3],u.x),u.y),mix(mix(r[4],r[5],u.x),mix(r[6],r[7],u.x),u.y),u.z); }
void main(){ vec3 p=vec3(uv,z); vec4 s=vec4(0.); float a=1.,n=0.;
  for(int k=0;k<5;k++){ float f=4.*exp2(float(k)); vec3 x=p*f;
    s.r+=a*g(x,f,1.); s.g+=a*(1.-abs(g(x,f,57.))*2.6); s.b+=a*g(x,f,113.); n+=a; a*=.56; }
  a=1.; float m=0.; for(int k=0;k<3;k++){ float f=14.*exp2(float(k)); s.a+=a*g(p*f,f,171.); m+=a; a*=.6; }
  o=vec4(s.r/n*1.25+.5, s.g/n, s.b/n*1.25+.5, s.a/m*1.1+.5); }`;

const COMMON = HEAD + `
uniform float time, aspect, still; uniform vec2 res, jitter, cell; uniform float cells, layer; uniform vec2 winH, winC; uniform sampler3D noise; uniform int frameNo;
${Object.keys(S.params).map(k => `uniform ${Array.isArray(S.params[k]) || typeof S.params[k] === 'string' ? 'vec3' : 'float'} ${k};`).join('\n')}
uint seed_; float rnd(){ seed_=seed_*747796405u+2891336453u; uint w=((seed_>>((seed_>>28u)+4u))^seed_)*277803737u; return float((w>>22u)^w)/4294967295.; }
float hash(vec2 p){ vec3 q=fract(vec3(p.xyx)*.1031); q+=dot(q,q.yzx+33.33); return fract((q.x+q.y)*q.z); }
vec3 hash3(vec3 p){ p=fract(p*vec3(.1031,.1030,.0973)); p+=dot(p,p.yxz+33.33); return fract((p.xxy+p.yxx)*p.zyx); }
mat2 rot(float a){ float c=cos(a),s=sin(a); return mat2(c,-s,s,c); }
// In a march the graphics card cannot know how fine to look, so it is told.
vec4 N3(vec3 p,float l){ return textureLod(noise,p,l); }
// Beyond the main display a flat picture of space would stretch more and more, and its stars with it. From there on the
// view turns at an even pace instead, so that stars keep their size. tf: how wide the view is.
vec2 turned(vec2 s,float tf){ const float e=1.7778; if(abs(s.x)<=e) return s; float a=atan(e*tf), th=a+(abs(s.x)-e)*tf/(1.+e*e*tf*tf); return vec2(sign(s.x)*tan(th)/tf, s.y*cos(a)/cos(th)); }
float fbm3(vec3 p){ return N3(p,0.).r*.62+N3(p*2.71+.31,0.).b*.38; }
// Stars in the direction d. n: how many across, keep: how many of them, px: how wide a pixel is there.
vec3 starsAt(vec3 d,float n,float keep,float px){
  vec3 a=abs(d); float ax; vec2 g;
  if(a.x>a.y&&a.x>a.z){ g=d.yz/a.x; ax=d.x>0.?1.:2.; } else if(a.y>a.z){ g=d.xz/a.y; ax=d.y>0.?3.:4.; } else { g=d.xy/a.z; ax=d.z>0.?5.:6.; }
  g*=n; vec2 id=floor(g),f=fract(g)-.5; vec3 h=hash3(vec3(id,ax*17.+n)); if(h.z>keep) return vec3(0.);
  float w=clamp(px*n,.002,.4), m=pow(fract(h.z*91.7/keep),16.), size=w*(.52+.62*m), dd=length(f-(h.xy-.5)*.7);
  float t=fract(h.x*57.3); vec3 c=t<.55?mix(vec3(.75,.85,1.),vec3(1.),t/.55):mix(vec3(1.,.93,.82),vec3(1.,.66,.42),(t-.55)/.45);
  float tw=1.+.22*sin(time*(.5+h.y*1.6)+h.x*40.);
  return c*(.055+.16*pow(fract(h.x*31.7),3.)+4.6*m)*tw*(exp(-dd*dd/(size*size))+.03*m*exp(-dd/(size*4.))*smoothstep(.5,.2,max(abs(f.x),abs(f.y))))*smoothstep(.40,.12,w);
}
`;
const NIGHT = `
// A night sky: few bright stars and many faint ones, more of them where more is high.
vec3 night(vec3 d,float w,float more){ return starsAt(d,18.,.12,w)*.9+starsAt(d.zxy,44.,.20,w)*.55+starsAt(d.yzx,110.,.30,w)*(.25+.8*more)+starsAt(d,230.,.42,w)*(.10+.9*more); }
vec3 ramp4(vec3 a,vec3 b,vec3 c,vec3 d,float t){ vec3 r=mix(a,b,smoothstep(0.,.33,t)); r=mix(r,c,smoothstep(.28,.68,t)); return mix(r,d,smoothstep(.62,1.05,t)); }
// Boiling cells: x how near the middle of one, y how near the wall between two.
vec2 boil(vec3 x){ vec3 i=floor(x); float a=9.,b=9.; for(int j=-1;j<=1;j++)for(int k=-1;k<=1;k++)for(int l=-1;l<=1;l++){ vec3 g=i+vec3(j,k,l), o=hash3(g+3.)*.9+.05; float d=length(x-g-o); if(d<a){ b=a; a=d; } else b=min(b,d); } return vec2(a,b-a); }
`;
const SCENE = COMMON + NIGHT + S.glsl + `
out vec4 o; void main(){ seed_=uint(gl_FragCoord.x)*1973u+uint(gl_FragCoord.y)*9277u+uint(frameNo)*26699u; rnd();
  vec2 at=floor(gl_FragCoord.xy)*cells+cell+.5;
  vec2 s=((at+jitter)/res*2.-1.)*winH+winC;
  vec3 c=scene(s,vec2(2./1440.)); o=vec4(layer>2.5?c:min(max(c,0.),vec3(60.)),1.); if(any(isnan(o))||any(isinf(o))) o=vec4(0.,0.,0.,1.); }`;
const MIX = HEAD + `out vec4 o; uniform sampler2D a,b; uniform float k,cells; uniform vec2 cell; uniform float fresh;
void main(){ ivec2 p=ivec2(gl_FragCoord.xy), c=ivec2(cells); vec4 h=texelFetch(b,p,0); if(fresh<.5&&(p%c)!=ivec2(cell)){ o=h; return; }
  o=mix(texelFetch(a,min(p/c,textureSize(a,0)-1),0),h,fresh>.5?0.:k); }`;
const DOWN = HEAD + `out vec4 o; uniform sampler2D t; uniform vec2 px; uniform float first;
vec3 T(vec2 d){ vec3 c=texture(t,uv+px*d).rgb; if(first>0.){ float l=max(c.r,max(c.g,c.b)); c*=1./(1.+l*.25); } return c; }
void main(){ o=vec4(T(vec2(0))*.25+(T(vec2(-1,-1))+T(vec2(1,-1))+T(vec2(-1,1))+T(vec2(1,1)))*.125+(T(vec2(-2,0))+T(vec2(2,0))+T(vec2(0,2))+T(vec2(0,-2)))*.0625,1.); }`;
const UP = HEAD + `out vec4 o; uniform sampler2D t; uniform vec2 px; uniform float gain;
void main(){ vec3 c=vec3(0.); for(int x=-1;x<=1;x++)for(int y=-1;y<=1;y++) c+=float((2-abs(x))*(2-abs(y)))/16.*texture(t,uv+px*vec2(x,y)).rgb; o=vec4(c*gain,1.); }`;
const TONE = COMMON + `out vec4 o; uniform sampler2D t,b; uniform float ex,bl,vig,starAmt; uniform vec2 shift,tp,out_;
vec3 film(vec3 x){ x*=.62; const mat3 A=mat3(.59719,.07600,.02840,.35458,.90834,.13383,.04823,.01566,.83777),B=mat3(1.60475,-.10208,-.00327,-.53108,1.10813,-.07276,-.07367,-.00605,1.07602);
  x=A*x; x=(x*(x+.0245786)-.000090537)/(x*(.983729*x+.4329510)+.238081); return clamp(B*x,0.,1.); }
vec3 sharp(vec2 p){ vec3 c=texture(t,p).rgb,n=texture(t,p+vec2(0,tp.y)).rgb,s=texture(t,p-vec2(0,tp.y)).rgb,e=texture(t,p+vec2(tp.x,0)).rgb,w=texture(t,p-vec2(tp.x,0)).rgb;
  vec3 lo=min(c,min(min(n,s),min(e,w))),hi=max(c,max(max(n,s),max(e,w))); return clamp(c+(c*4.-n-s-e-w)*.11,lo,hi); }
void main(){ vec2 p=uv; vec3 c=sharp(p);
  if(starAmt>0.){ vec2 s=((p)*2.-1.)*vec2(aspect,1.); vec3 d=normalize(vec3(s*.62,1.)); float px=1.24/out_.y; float veil=exp(-dot(c,vec3(.33))*3.2);
    c+=(starsAt(d,26.,.35,px)+starsAt(d.yxz,58.,.34,px)*.6+starsAt(vec3(d.xy+shift*.8,d.z),120.,.4,px)*.4)*starAmt*veil; }
  c=mix(c,texture(b,p).rgb,.040*bl)+texture(b,p).rgb*.022*bl; c*=ex; 
  c=pow(film(c),vec3(1./2.2)); float g=hash(gl_FragCoord.xy+fract(time)*61.); o=vec4(c+(g-.5)*(1./255.),1.); }`;

function program(fs) {
  const p = gl.createProgram();
  for (const [k, s] of [[gl.VERTEX_SHADER, VS], [gl.FRAGMENT_SHADER, fs]]) {
    const sh = gl.createShader(k); gl.shaderSource(sh, s); gl.compileShader(sh);
    if (!gl.getShaderParameter(sh, gl.COMPILE_STATUS)) throw Error(gl.getShaderInfoLog(sh));
    gl.attachShader(p, sh);
  }
  gl.linkProgram(p);
  if (!gl.getProgramParameter(p, gl.LINK_STATUS)) throw Error(gl.getProgramInfoLog(p));
  const at = {}; let unit = 0;
  for (let i = 0, n = gl.getProgramParameter(p, gl.ACTIVE_UNIFORMS); i < n; i++) {
    const u = gl.getActiveUniform(p, i), tex = u.type === gl.SAMPLER_2D || u.type === gl.SAMPLER_3D;
    at[u.name] = { loc: gl.getUniformLocation(p, u.name), type: u.type, unit: tex ? unit++ : 0 };
  }
  return { p, at };
}
function draw(pr, fb, w, h, u) {
  gl.bindFramebuffer(gl.FRAMEBUFFER, fb); gl.viewport(0, 0, w, h); gl.useProgram(pr.p);
  for (const k in pr.at) {
    const a = pr.at[k], v = u[k]; if (v === undefined) continue;
    if (a.unit !== undefined && (a.type === gl.SAMPLER_2D || a.type === gl.SAMPLER_3D)) { gl.activeTexture(gl.TEXTURE0 + a.unit); gl.bindTexture(a.type === gl.SAMPLER_3D ? gl.TEXTURE_3D : gl.TEXTURE_2D, v); gl.uniform1i(a.loc, a.unit); }
    else if (a.type === gl.INT) gl.uniform1i(a.loc, v);
    else if (a.type === gl.FLOAT) gl.uniform1f(a.loc, v);
    else if (a.type === gl.FLOAT_VEC2) gl.uniform2fv(a.loc, v);
    else gl.uniform3fv(a.loc, v);
  }
  gl.drawArrays(gl.TRIANGLES, 0, 3);
}
function target(w, h) {
  const fb = gl.createFramebuffer(), t = gl.createTexture();
  gl.bindTexture(gl.TEXTURE_2D, t); gl.texImage2D(gl.TEXTURE_2D, 0, gl.RGBA16F, w, h, 0, gl.RGBA, gl.HALF_FLOAT, null);
  for (const k of [gl.TEXTURE_MIN_FILTER, gl.TEXTURE_MAG_FILTER]) gl.texParameteri(gl.TEXTURE_2D, k, gl.LINEAR);
  for (const k of [gl.TEXTURE_WRAP_S, gl.TEXTURE_WRAP_T]) gl.texParameteri(gl.TEXTURE_2D, k, gl.CLAMP_TO_EDGE);
  gl.bindFramebuffer(gl.FRAMEBUFFER, fb); gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, gl.TEXTURE_2D, t, 0);
  return { fb, t, w, h, free() { gl.deleteFramebuffer(fb); gl.deleteTexture(t); } };
}
function noise3d(n) {
  const pr = program(NOISE), t = gl.createTexture(), fb = gl.createFramebuffer();
  gl.bindTexture(gl.TEXTURE_3D, t); gl.texStorage3D(gl.TEXTURE_3D, Math.log2(n) + 1, gl.RGBA8, n, n, n);
  for (let z = 0; z < n; z++) {
    gl.bindFramebuffer(gl.FRAMEBUFFER, fb); gl.framebufferTextureLayer(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0, t, 0, z);
    draw(pr, fb, n, n, { z: (z + 0.5) / n });
  }
  gl.bindTexture(gl.TEXTURE_3D, t); gl.generateMipmap(gl.TEXTURE_3D);
  gl.texParameteri(gl.TEXTURE_3D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR); gl.texParameteri(gl.TEXTURE_3D, gl.TEXTURE_MAG_FILTER, gl.LINEAR);
  for (const k of [gl.TEXTURE_WRAP_S, gl.TEXTURE_WRAP_T, gl.TEXTURE_WRAP_R]) gl.texParameteri(gl.TEXTURE_3D, k, gl.REPEAT);
  gl.deleteFramebuffer(fb); return t;
}
const linear = h => [1, 3, 5].map(i => Math.pow(parseInt(h.slice(i, i + 2), 16) / 255, 2.2));
const params = () => Object.fromEntries(Object.entries(S.params).map(([k, v]) => [k, typeof v === 'string' ? linear(v) : v]));
const halton = (i, b) => { let f = 1, r = 0; while (i > 0) { f /= b; r += f * (i % b); i = Math.floor(i / b); } return r; };

const ORDER = [[0, 0], [1, 1], [1, 0], [0, 1]];
const layer = +(q.get('layer') || 0);
const win = q.has('win') ? q.get('win').split(',').map(Number) : null; // which part of the scene: half width, half height, centre

let C = +(q.get('cells') || 2), P, noise, now_, hist = [], chain = [], W = 0, H = 0, n = 0, fresh = true;
function setup() {
  gl.bindVertexArray(gl.createVertexArray());
  noise = noise3d(128);
  P = { scene: program(SCENE), mix: program(MIX), down: program(DOWN), up: program(UP), tone: program(TONE) };
}
function resize() {
  const d = window.devicePixelRatio || 1;
  canvas.width = Math.max(1, Math.round(innerWidth * d)); canvas.height = Math.max(1, Math.round(innerHeight * d));
  const k = Math.min(user.scale * S.soft, Math.sqrt((+q.get('cap') || 3.7e6) / (canvas.width * canvas.height)));
  W = Math.max(16, Math.round(canvas.width * k)); H = Math.max(16, Math.round(canvas.height * k));
  for (const t of [now_, ...hist, ...chain]) t && t.free();
  now_ = target(Math.ceil(W / C), Math.ceil(H / C)); hist = [target(W, H), target(W, H)]; chain = [];
  for (let i = 0, w = W, h = H; i < 7; i++) { w = Math.max(2, w >> 1); h = Math.max(2, h >> 1); chain.push(target(w, h)); }
  fresh = true;
}
const pointer = { x: 0, y: 0, sx: 0, sy: 0 };
addEventListener('mousemove', e => { pointer.x = e.clientX / innerWidth - 0.5; pointer.y = 0.5 - e.clientY / innerHeight; });

function sample(t, keep) {
  n++;
  const cell = C > 1 ? ORDER[n % 4] : [0, 0], k = Math.floor(n / (C * C)) % 64 + 1; // each pixel goes through all the points in it
  const u = { time: t, aspect: W / H, res: [W, H], jitter: [halton(k, 2) - 0.5, halton(k, 3) - 0.5], cell, cells: C, layer, winH: win ? win.slice(0, 2) : [W / H, 1], winC: win ? win.slice(2) : [0, 0], noise, frameNo: n, ...params() };
  draw(P.scene, now_.fb, now_.w, now_.h, u);
  draw(P.mix, hist[1].fb, W, H, { a: now_.t, b: hist[0].t, k: keep, cell, cells: C, fresh: fresh ? 1 : 0 });
  hist.reverse(); fresh = false;
}
function show(t, dt) {
  const e = 1 - Math.exp(-dt * 1.6); pointer.sx += (pointer.x - pointer.sx) * e; pointer.sy += (pointer.y - pointer.sy) * e;
  const D = S.drift, shift = [Math.sin(t * 0.05) * 0.004 * D + pointer.sx * 0.012 * user.parallax, Math.sin(t * 0.037 + 1) * 0.004 * D + pointer.sy * 0.012 * user.parallax];
  let from = hist[0];
  chain.forEach((c, i) => { draw(P.down, c.fb, c.w, c.h, { t: from.t, px: [1 / from.w, 1 / from.h], first: i ? 0 : 1 }); from = c; });
  gl.enable(gl.BLEND); gl.blendFunc(gl.ONE, gl.ONE);
  for (let i = chain.length - 1; i > 0; i--) draw(P.up, chain[i - 1].fb, chain[i - 1].w, chain[i - 1].h, { t: chain[i].t, px: [1 / chain[i].w, 1 / chain[i].h], gain: 0.8 });
  gl.disable(gl.BLEND);
  draw(P.tone, null, canvas.width, canvas.height, { t: hist[0].t, b: chain[0].t, ex: S.exposure * user.brightness, bl: S.bloom, vig: S.vignette, starAmt: S.stars, shift, tp: [1 / W, 1 / H], out_: [canvas.width, canvas.height], time: t, aspect: W / H, res: [W, H], noise, ...params() });
}
let t = +(q.get('t') || 30), last = 0, due = 0, dirty = true;
function loop(now) {
  requestAnimationFrame(loop);
  if (paused || document.hidden || gl.isContextLost()) { last = now; return; }
  if (now < due - 1) return;
  due = Math.max(due + 1000 / Math.max(5, fpsLimit), now);
  if (dirty) { dirty = false; resize(); }
  const dt = Math.min(0.1, (now - last) / 1000); last = now; t += dt * user.speed; // no jump after a pause
  sample(t, Math.min(S.memory, 1 - 1 / (Math.floor(n / (C * C)) + 1))); show(t, dt);
}
// Wallpaper Engine tells the page about the user's settings through this object.
window.wallpaperPropertyListener = {
  applyUserProperties(p) {
    for (const k of ['speed', 'brightness', 'parallax']) if (p[k]) user[k] = +p[k].value / 100;
    if (p.quality) { user.scale = +p.quality.value; dirty = true; }
  },
  applyGeneralProperties(p) { if (p.fps) fpsLimit = p.fps; },
  setPaused(v) { paused = v; },
};
addEventListener('resize', () => { dirty = true; });
canvas.addEventListener('webglcontextlost', e => e.preventDefault());
canvas.addEventListener('webglcontextrestored', () => { now_ = null; hist = []; chain = []; setup(); dirty = true; });
try { setup(); } catch (e) { return giveUp(e.message); }
if (q.has('still')) { // for pictures: one moment, seen many times
  resize(); let i = 0; window.more = k => { for (let j = 0; j < k; j++) { const m = Math.floor(i / (C * C)); sample(t, m / (m + 1)); i++; } show(t, 0); gl.finish(); return i; };
  window.play = (s, dt, k) => { t = s; for (let j = 0; j < k; j++) sample(t, S.memory); show(t, dt); }; window.at = s => { t = s; i = 0; fresh = true; };
  // The plain numbers of the picture, for maps that are not colours.
  window.grab = () => { gl.bindFramebuffer(gl.FRAMEBUFFER, hist[0].fb); const f = new Float32Array(W * H * 4); gl.readPixels(0, 0, W, H, gl.RGBA, gl.FLOAT, f); const b = new Uint8Array(f.buffer); let s = ''; for (let k = 0; k < b.length; k += 32768) s += String.fromCharCode.apply(null, b.subarray(k, k + 32768)); return btoa(s); };
  window.READY = true;
} else requestAnimationFrame(loop);
})();
