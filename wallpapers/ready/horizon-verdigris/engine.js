// Event Horizon: one renderer, many black holes. Plain WebGL2, no libraries, works from file://.
//
// How it stays light: light bending is expensive but never changes for a fixed camera. The BAKE pass traces every
// ray once and stores where it meets the disk and where it leaves. Each frame then only looks that up and animates
// gas and stars on top. Only a resize or a camera change bakes again.
//
// Units: the horizon is at r = 1. The disk lies in y = 0.
(() => {
'use strict';
const S = Object.assign({
  // camera
  distance: 17, tilt: 9, roll: 0, fov: 46, x: 0, y: 0.04,
  // disk
  inner: 2.6, outer: 11, thickness: 0.34, density: 1, spin: 1, beaming: 1, spiral: 0.5, streaks: 1, clumps: 0.5, gaps: 0,
  ramp: ['#1a0500', '#b8430c', '#ffb257', '#fff3dc'], glow: 1,
  // sky
  stars: 1, starTint: '#cfe0ff', nebula: 0.5, nebulaA: '#1b2a52', nebulaB: '#3d1c10',
  // extras
  jets: 0, jetColor: '#8a5cff', planet: 0, planetColor: '#ff5a3c', exposure: 1, bloom: 1,
}, window.SCENE || {});

// What the user can change in Wallpaper Engine, and what the page address can for testing (?t=40&still=1&scale=0.5).
const q = new URLSearchParams(location.search);
const user = { speed: 1, scale: +(q.get('scale') || 0.75), brightness: 1, parallax: 1, heat: 0 };
let fpsLimit = +(q.get('fps') || 30), paused = false;

const canvas = document.getElementById('c');
const gl = canvas.getContext('webgl2', { alpha: false, antialias: false, depth: false, powerPreference: 'default', preserveDrawingBuffer: q.has('still') });
const giveUp = why => { document.body.classList.add('fallback'); console.error('Event Horizon: ' + why); };
if (!gl) return giveUp('no WebGL2');
if (!gl.getExtension('EXT_color_buffer_float')) return giveUp('no float render targets');
const floatLinear = !!gl.getExtension('OES_texture_float_linear');
const aniso = gl.getExtension('EXT_texture_filter_anisotropic');

const VS = `#version 300 es
out vec2 uv; void main(){ vec2 p = vec2((gl_VertexID<<1)&2, gl_VertexID&2); uv = p; gl_Position = vec4(p*2.-1.,0.,1.); }`;
const HEAD = `#version 300 es
precision highp float; precision highp int; in vec2 uv;
#define PI 3.14159265
`;

// ------------------------------------------------------------------ bake: trace once
const OVERSCAN = 1.10; // room for the slow drift and the pointer
const BAKE = HEAD + `
layout(location=0) out vec4 c0; layout(location=1) out vec4 c1; layout(location=2) out vec4 c2; layout(location=3) out vec4 sky;
uniform float aspect, dist, tilt, roll, fov, outer; uniform vec2 center;
void main(){
  vec2 s = (uv*2.-1.)*vec2(aspect,1.)*${OVERSCAN.toFixed(2)};
  s -= center*2.;
  float cr=cos(roll), sr=sin(roll); s = mat2(cr,-sr,sr,cr)*s;
  vec3 ro = dist*vec3(0., sin(tilt), -cos(tilt));
  vec3 f = normalize(-ro), r = normalize(cross(vec3(0.,1.,0.), f)), u = cross(f,r);
  vec3 v = normalize(f + (s.x*r + s.y*u)*tan(fov*.5)), p = ro;
  vec3 h = cross(p,v); float h2 = dot(h,h);
  vec4 hit[3]; hit[0]=hit[1]=hit[2]=vec4(1e4,1e4,64.,0.);
  int n = 0; float alive = 1.;
  for (int i=0;i<900;i++){
    float r1 = length(p);
    float dt = clamp(.035*r1, .012, .5);
    vec3 a = -1.5*h2*p/pow(r1,5.);
    vec3 vm = v + a*dt*.5, pn = p + vm*dt;
    float r2 = length(pn);
    vec3 vn = vm - 1.5*h2*pn/pow(r2,5.)*dt*.5;
    if (p.y*pn.y < 0. && n < 3){
      float k = p.y/(p.y-pn.y); vec3 e = mix(p,pn,k), d = mix(v,vn,k);
      if (length(e.xz) < outer*1.6){
        vec2 sl = d.xz/d.y; float m = length(sl); sl *= min(1., 9./max(m,1e-4));
        // 64 with the sign of the way up or down, so that four numbers are enough
        hit[n++] = vec4(e.xz, sl.x + (d.y>0.?64.:-64.), sl.y);
      }
    }
    p = pn; v = vn;
    if (r2 < 1.){ alive = 0.; break; }
    if (r2 > dist*1.3 && dot(p,v) > 0.) break;
  }
  c0=hit[0]; c1=hit[1]; c2=hit[2]; sky = vec4(normalize(v), alive);
}`;

// ------------------------------------------------------------------ the far sky, painted once
const SKY = HEAD + `
out vec4 o; uniform vec3 na, nb;
float h(vec3 p){ p = fract(p*.3183099+.1); p *= 17.; return fract(p.x*p.y*p.z*(p.x+p.y+p.z)); }
float n(vec3 x){ vec3 i=floor(x), f=fract(x); f=f*f*(3.-2.*f);
  return mix(mix(mix(h(i),h(i+vec3(1,0,0)),f.x),mix(h(i+vec3(0,1,0)),h(i+vec3(1,1,0)),f.x),f.y),
             mix(mix(h(i+vec3(0,0,1)),h(i+vec3(1,0,1)),f.x),mix(h(i+vec3(0,1,1)),h(i+vec3(1,1,1)),f.x),f.y),f.z); }
float fbm(vec3 p){ float a=.5,s=0.; for(int i=0;i<6;i++){ s+=a*n(p); p=p*2.03+7.1; a*=.5; } return s; }
void main(){
  float ph=(uv.x*2.-1.)*PI, th=(uv.y-.5)*PI; vec3 d=vec3(cos(th)*cos(ph),sin(th),cos(th)*sin(ph))+4.;
  vec3 w = d + .55*vec3(fbm(d*2.),fbm(d*2.+9.),fbm(d*2.+17.));
  float a = smoothstep(.46,.86,fbm(w*2.1)), b = smoothstep(.5,.85,fbm(w*2.7+31.));
  float dust = smoothstep(.35,.7,fbm(w*4.+3.));
  o = vec4((na*a*1.25 + nb*b)*mix(.25,1.,dust), 1.);
}`;

// ------------------------------------------------------------------ every frame
const SCENE = HEAD + `
out vec4 o;
uniform sampler2D h0,h1,h2,hs,noise,far;
uniform float time, aspect, inner, outer, thick, dens, spin, beam, spiral, streaks, clumps, gaps, glow, heat;
uniform float starAmt, nebAmt, jets, planet, dist, tilt, roll, fov, still;
uniform vec3 r0,r1,r2,r3, starTint, jetCol, planetCol; uniform vec2 shift, center; uniform float zoom;
const float T = 48.;

vec3 ramp(float t){ t=clamp(t,0.,1.);
  vec3 c = mix(r0,r1,smoothstep(0.,.38,t)); c = mix(c,r2,smoothstep(.3,.72,t)); return mix(c,r3,smoothstep(.7,1.,t)); }

// Gas in one sheet of the disk: x = how much, y = how bright its threads are.
vec2 gas(vec2 p, vec2 dx, vec2 dy, float layer){
  float r = length(p), ph = atan(p.y,p.x);
  float rr = max(r*r,1e-3);
  // Derivatives by hand: atan jumps at its seam and would draw a line there.
  float dr1=dot(p,dx)/r, dr2=dot(p,dy)/r, da1=(p.x*dx.y-p.y*dx.x)/rr, da2=(p.x*dy.y-p.y*dy.x)/rr;
  float om = 1.9*spin*pow(r,-1.5);
  float broad=0., fine=0., blob=0.;
  for (int k=0;k<2;k++){
    // Gas further in turns faster and would wind itself up for ever. Two copies take turns instead, each starting anew while unseen.
    float x = fract(time/T + float(k)*.5), w = 1.-abs(2.*x-1.), id = floor(time/T + float(k)*.5);
    float a = ph/(2.*PI) + om*(x-.5)*T/(2.*PI);
    vec2 seed = vec2(float(k)*.37 + id*.173, layer*.217 + float(k)*.61 + id*.311);
    float lr = spiral*log(r);
    vec2 g1=vec2(da1/(2.*PI)+spiral*dr1/r, dr1), g2=vec2(da2/(2.*PI)+spiral*dr2/r, dr2);
    vec4 b = textureGrad(noise, vec2(a+lr, r*.085)+seed, g1*vec2(1.,.085), g2*vec2(1.,.085));
    vec2 st = vec2(3.,.30);
    vec4 f = textureGrad(noise, vec2((a+lr)*3., r*.30 + (b.r-.5)*.22)+seed.yx, g1*st, g2*st);
    vec2 s2 = vec2(2.,1.05);
    vec4 e = textureGrad(noise, vec2((a+lr)*2., r*1.05 + (b.r-.5)*.5)+seed, g1*s2, g2*s2);
    broad += w*b.r; fine += w*(f.g*.55+e.g*.45); blob += w*b.a;
  }
  fine = smoothstep(.26,.80,fine); broad = smoothstep(.18,.82,broad);
  float edge = smoothstep(inner*.93, inner*1.22, r) * (1.-smoothstep(outer*.42, outer, r + (broad-.5)*outer*.55));
  float m = mix(.5, broad*fine*1.15 + fine*fine*.42 + broad*.26 - .06, streaks);
  m = mix(m, m*smoothstep(.30,.66,blob)*1.7, clumps*smoothstep(inner,outer*.7,r));
  float g = 1.;
  if (gaps>0.) { float k = sin(r*2.3+1.)*.5+.5; g = mix(1., smoothstep(.12,.5,k)*(.5+.5*smoothstep(0.,.3,abs(r-outer*.52)/1.2)), gaps); }
  return vec2(max(m,0.)*edge*g, fine);
}

void disk(sampler2D tex, vec2 q, inout vec3 col, inout float T_){
  vec4 e = texture(tex,q);
  float up = sign(e.z); vec2 sl = vec2(e.z-64.*up, e.w);
  if (T_<.01 || dot(e.xy,e.xy) > outer*outer*2.4 || abs(sl.x)>10.) return;
  vec2 dx=dFdx(e.xy), dy=dFdy(e.xy);
  float lim = 2.5; dx*=min(1.,lim/max(length(dx),1e-4)); dy*=min(1.,lim/max(length(dy),1e-4));
  const int L = 5;
  for (int j=0;j<L;j++){
    float hh = (1.-2.*float(j)/float(L-1));
    float r = length(e.xy), H = thick*(.35+.65*r/outer*1.6);
    vec2 p = e.xy - sl*0. + sl*(-up)*hh*H*1.; r = length(p);
    if (r < inner*.9 || r > outer*1.35) continue;
    vec2 g = gas(p,dx,dy,float(j));
    if (g.x < .002) continue;
    // Light from gas that comes towards us is brighter and hotter.
    vec3 way = -up*normalize(vec3(sl.x,1.,sl.y));
    float v = min(.62, sqrt(.5/max(r-1.,.6))); vec2 tang = vec2(-p.y,p.x)/r*-1.;
    float mu = dot(way.xz,tang)*v;
    float D = sqrt(1.-v*v)/(1.-mu)*sqrt(max(1.-1./r,.05)); D = mix(1., D*1.18, beam);
    float heatr = pow(inner/r,.72);
    float t = heatr*(.42+.62*g.y)*mix(1.,D,.55)*(1.+heat*.35);
    float prof = 1.-abs(hh)*.35;
    float a = 1.-exp(-g.x*dens*prof*1.05*(1.+.12*min(length(sl),6.)));
    vec3 em = ramp(t*1.02)*(.10+2.1*pow(t,1.9))*(.50+1.0*g.y)*pow(D,2.1)*glow*(1.+heat);
    col += T_*a*em; T_ *= 1.-a*.93;
  }
}

vec3 hash3(vec3 p){ p=fract(p*vec3(.1031,.1030,.0973)); p+=dot(p,p.yxz+33.33); return fract((p.xxy+p.yxx)*p.zyx); }
vec3 starLayer(vec3 d, float n, float keep){
  vec3 a=abs(d); float ax; vec2 g;
  if(a.x>a.y&&a.x>a.z){ g=d.yz/a.x; ax=d.x>0.?1.:2.; } else if(a.y>a.z){ g=d.xz/a.y; ax=d.y>0.?3.:4.; } else { g=d.xy/a.z; ax=d.z>0.?5.:6.; }
  g*=n; vec2 id=floor(g), f=fract(g)-.5; vec3 h=hash3(vec3(id,ax*17.+n));
  if (h.z>keep) return vec3(0.);
  float px = clamp(length(vec2(length(dFdx(d)),length(dFdy(d))))*n*.75, .01, .5);
  float mag = pow(fract(h.z*91.7),7.);
  float size = max(px*(.70+mag*.35), .010), dd = length(f-(h.xy-.5)*.7);
  float tw = .82+.18*sin(time*(.6+h.x*1.7)+h.y*40.);
  vec3 c = mix(starTint, mix(vec3(1.,.72,.5),vec3(.65,.8,1.),h.x), .45);
  return c*(.14+2.2*mag)*tw*exp(-dd*dd/(size*size))*smoothstep(.34,.10,px);
}

void main(){
  vec2 q = (uv-.5)*zoom/${OVERSCAN.toFixed(2)} + .5 + shift;
  vec3 col = vec3(0.); float see = 1.;
  disk(h0,q,col,see); disk(h1,q,col,see); disk(h2,q,col,see);
  vec4 s = texture(hs,q);
  vec3 bg = vec3(0.);
  if (s.w>.02 && see>.01){
    float a=time*.0028; vec3 d=normalize(s.xyz); d.xz=mat2(cos(a),-sin(a),sin(a),cos(a))*d.xz;
    vec2 eq=vec2(atan(d.z,d.x)/(2.*PI)+.5, asin(clamp(d.y,-1.,1.))/PI+.5);
    bg = textureLod(far,eq,0.).rgb*nebAmt;
    bg += (starLayer(d,30.,.30)*.8+starLayer(d.zxy,62.,.34)*.4+starLayer(d.yzx,12.,.14)*1.5)*starAmt;
    bg *= smoothstep(.5,1.,s.w);
  }
  // The rays of a straight camera, for what stands in front of it all.
  vec2 sc=((q*2.-1.)*vec2(aspect,1.)*${OVERSCAN.toFixed(2)}-center*2.);
  vec2 rs=mat2(cos(roll),-sin(roll),sin(roll),cos(roll))*sc;
  if (jets>0.){
    vec3 ro=dist*vec3(0.,sin(tilt),-cos(tilt)), f=normalize(-ro), rt=normalize(cross(vec3(0.,1.,0.),f)), u=cross(f,rt);
    vec3 rd=normalize(f+(rs.x*rt+rs.y*u)*tan(fov*.5));
    float t=-dot(ro.xz,rd.xz)/max(dot(rd.xz,rd.xz),1e-4); vec3 c=ro+rd*t; float y=abs(c.y), d=length(c.xz);
    float turn = texture(noise, vec2(c.x*.05+sign(c.y)*.3, y*.045-time*.035)).g, knots=texture(noise, vec2(.3+sign(c.y)*.2, y*.05-time*.05)).r;
    float w=.16+.075*y+.02*y*turn, core=exp(-d*d/(w*w*.12)), mantle=exp(-d*d/(w*w));
    float fade=smoothstep(.9,2.6,y)*exp(-y*.17);
    vec3 J=(jetCol*mantle*(.35+1.1*turn)+mix(jetCol,vec3(1.),.65)*core*(.5+1.3*knots))*fade*jets;
    col += J*(c.y<0.?see:1.);
  }
  col += bg*see;
  if (planet>0.){
    vec2 P=(uv*2.-1.)*vec2(aspect,1.) - vec2(.18,-2.18) - shift*3.; float R=1.62, l=length(P)/R;
    vec2 toHole=normalize(center*2.-vec2(.18,-2.18)); float lit=max(dot(P/max(length(P),1e-3),toHole),0.);
    float atm=exp(-max(l-1.,0.)*70.)*pow(lit,6.)*step(1.,l);
    float body=smoothstep(1.002,.998,l);
    vec3 N=vec3(P/R,sqrt(max(1.-l*l,0.))); vec2 g=vec2(atan(N.x,N.z)*.42+time*.0006,N.y*.62);
    float n1=texture(noise,g*2.).r*.6+texture(noise,g*7.+.3).b*.4;
    float rim=pow(l,70.)*pow(lit,4.);
    vec3 S=planetCol*(.004+.16*n1*n1*pow(l,9.)*pow(lit,2.))+mix(planetCol,vec3(1.,.85,.75),.35)*rim*1.1;
    col=mix(col,S*planet,body)+planetCol*atm*.6*planet;
  }
  o=vec4(min(col,vec3(40.)),1.);
}`;

const DOWN = HEAD + `out vec4 o; uniform sampler2D t; uniform vec2 px; uniform float first;
void main(){ vec3 a=texture(t,uv+px*vec2(-1,-1)).rgb+texture(t,uv+px*vec2(1,-1)).rgb+texture(t,uv+px*vec2(-1,1)).rgb+texture(t,uv+px*vec2(1,1)).rgb;
  vec3 c=a*.125+texture(t,uv).rgb*.5; if(first>0.){ float l=max(c.r,max(c.g,c.b)); c*=smoothstep(.5,2.2,l); c=c/(1.+l*.25);} o=vec4(c,1.); }`;
const UP = HEAD + `out vec4 o; uniform sampler2D t; uniform vec2 px; uniform float gain;
void main(){ vec3 c=vec3(0.); for(int x=-1;x<=1;x++)for(int y=-1;y<=1;y++){ float w=float((2-abs(x))*(2-abs(y)))/16.; c+=w*texture(t,uv+px*vec2(x,y)).rgb; } o=vec4(c*gain,1.); }`;
const TONE = HEAD + `out vec4 o; uniform sampler2D t,b; uniform float ex,bl;
vec3 aces(vec3 x){ return clamp((x*(2.51*x+.03))/(x*(2.43*x+.59)+.14),0.,1.); }
void main(){ vec3 c=texture(t,uv).rgb+texture(b,uv).rgb*bl; c*=ex;
  // A little darker at the top and the bottom, where the islands and the dock are.
  float y=uv.y; c*=mix(.62,1.,smoothstep(0.,.13,y))*mix(.62,1.,smoothstep(0.,.11,1.-y));
  vec2 v=uv-.5; c*=1.-dot(v,v)*.55; c=pow(aces(c*.72),vec3(1./2.2)); o=vec4(c,dot(c,vec3(.299,.587,.114))); }`;
const FXAA = HEAD + `out vec4 o; uniform sampler2D t; uniform vec2 px; uniform float time;
float h(vec2 p){ return fract(sin(dot(p,vec2(12.9898,78.233))+time)*43758.5453); }
void main(){ float a=texture(t,uv+px*vec2(-1,-1)).a,b=texture(t,uv+px*vec2(1,-1)).a,c=texture(t,uv+px*vec2(-1,1)).a,d=texture(t,uv+px*vec2(1,1)).a; vec4 m=texture(t,uv);
  float lo=min(m.a,min(min(a,b),min(c,d))),hi=max(m.a,max(max(a,b),max(c,d))); vec2 g=vec2(-((a+b)-(c+d)),(a+c)-(b+d));
  float k=max((a+b+c+d)*.03125,.0078); g=clamp(g/(min(abs(g.x),abs(g.y))+k),-6.,6.)*px;
  vec3 A=.5*(texture(t,uv+g*(1./3.-.5)).rgb+texture(t,uv+g*(2./3.-.5)).rgb),B=A*.5+.25*(texture(t,uv-g*.5).rgb+texture(t,uv+g*.5).rgb);
  float l=dot(B,vec3(.299,.587,.114)); vec3 r=(l<lo||l>hi)?A:B; o=vec4(r+(h(gl_FragCoord.xy)-.5)/200.,1.); }`;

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
    const u = gl.getActiveUniform(p, i);
    at[u.name] = { loc: gl.getUniformLocation(p, u.name), type: u.type, unit: u.type === gl.SAMPLER_2D ? unit++ : 0 };
  }
  return { p, at };
}
function draw(pr, target, w, h, u) {
  gl.bindFramebuffer(gl.FRAMEBUFFER, target); gl.viewport(0, 0, w, h); gl.useProgram(pr.p);
  for (const k in u) {
    const a = pr.at[k], v = u[k]; if (!a) continue;
    if (a.type === gl.SAMPLER_2D) { gl.activeTexture(gl.TEXTURE0 + a.unit); gl.bindTexture(gl.TEXTURE_2D, v); gl.uniform1i(a.loc, a.unit); }
    else if (a.type === gl.FLOAT) gl.uniform1f(a.loc, v);
    else if (a.type === gl.FLOAT_VEC2) gl.uniform2fv(a.loc, v);
    else gl.uniform3fv(a.loc, v);
  }
  gl.drawArrays(gl.TRIANGLES, 0, 3);
}
function texture(w, h, inner, format, type, filter, wrap, data = null) {
  const t = gl.createTexture(); gl.bindTexture(gl.TEXTURE_2D, t);
  gl.texImage2D(gl.TEXTURE_2D, 0, inner, w, h, 0, format, type, data);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, filter); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MAG_FILTER, filter);
  gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_S, wrap); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_WRAP_T, wrap);
  return t;
}
function target(w, h, n, inner, type, filter) {
  const fb = gl.createFramebuffer(), tex = [];
  gl.bindFramebuffer(gl.FRAMEBUFFER, fb);
  for (let i = 0; i < n; i++) {
    tex.push(texture(w, h, inner, gl.RGBA, type, filter, gl.CLAMP_TO_EDGE));
    gl.framebufferTexture2D(gl.FRAMEBUFFER, gl.COLOR_ATTACHMENT0 + i, gl.TEXTURE_2D, tex[i], 0);
  }
  gl.drawBuffers(tex.map((_, i) => gl.COLOR_ATTACHMENT0 + i));
  return { fb, tex, w, h, free() { gl.deleteFramebuffer(fb); tex.forEach(t => gl.deleteTexture(t)); } };
}

// Noise that repeats without a seam. r: clouds, g: threads, b: ridges, a: blobs.
function noise(size) {
  let seed = 7; const rnd = () => (seed = (seed * 16807) % 2147483647) / 2147483647;
  const lattice = Array.from({ length: 4 }, () => Float32Array.from({ length: 65536 }, rnd));
  const value = (L, x, y, px, py) => {
    const xi = Math.floor(x), yi = Math.floor(y), fx = x - xi, fy = y - yi, u = fx * fx * (3 - 2 * fx), v = fy * fy * (3 - 2 * fy);
    const at = (i, j) => L[(((j % py) * 251 + (i % px)) * 1 + px * 31) & 65535];
    const a = at(xi, yi), b = at(xi + 1, yi), c = at(xi, yi + 1), d = at(xi + 1, yi + 1);
    return a + (b - a) * u + (c - a) * v + (a - b - c + d) * u * v;
  };
  const fbm = (L, x, y, fx, fy, oct, ridge) => {
    let s = 0, a = 0.5, n = 0;
    for (let o = 0; o < oct; o++) { let v = value(L, x * fx, y * fy, fx, fy); if (ridge) v = 1 - Math.abs(2 * v - 1); s += a * v; n += a; a *= 0.55; fx *= 2; fy *= 2; }
    return s / n;
  };
  const out = new Uint8Array(size * size * 4), wide = (v, k) => Math.max(0, Math.min(255, ((v - 0.5) * k + 0.5) * 255));
  for (let y = 0, i = 0; y < size; y++) for (let x = 0; x < size; x++, i += 4) {
    const u = x / size, v = y / size;
    out[i] = wide(fbm(lattice[0], u, v, 4, 5, 6), 1.8);
    out[i + 1] = wide(fbm(lattice[1], u, v, 3, 22, 4), 2.0);
    out[i + 2] = wide(fbm(lattice[2], u, v, 5, 5, 5, true), 1.7);
    out[i + 3] = wide(fbm(lattice[3], u, v, 7, 4, 4), 2.0);
  }
  const t = texture(size, size, gl.RGBA8, gl.RGBA, gl.UNSIGNED_BYTE, gl.LINEAR, gl.REPEAT, out);
  gl.generateMipmap(gl.TEXTURE_2D); gl.texParameteri(gl.TEXTURE_2D, gl.TEXTURE_MIN_FILTER, gl.LINEAR_MIPMAP_LINEAR);
  if (aniso) gl.texParameterf(gl.TEXTURE_2D, aniso.TEXTURE_MAX_ANISOTROPY_EXT, 4);
  return t;
}

const linear = hex => [1, 3, 5].map(i => Math.pow(parseInt(hex.slice(i, i + 2), 16) / 255, 2.2));
const rad = d => d * Math.PI / 180;
let P, noiseTex, far, baked, hdr, ldr, chain = [], W = 0, H = 0;

function setup() {
  P = { bake: program(BAKE), sky: program(SKY), scene: program(SCENE), down: program(DOWN), up: program(UP), tone: program(TONE), fxaa: program(FXAA) };
  gl.bindVertexArray(gl.createVertexArray());
  noiseTex = noise(512);
  far = target(1024, 512, 1, gl.RGBA16F, gl.HALF_FLOAT, gl.LINEAR);
  draw(P.sky, far.fb, 1024, 512, { na: linear(S.nebulaA), nb: linear(S.nebulaB) });
}
function resize() {
  const d = window.devicePixelRatio || 1;
  canvas.width = Math.max(1, Math.round(innerWidth * d)); canvas.height = Math.max(1, Math.round(innerHeight * d));
  // Whatever the screen, never more than about a 1440p picture.
  const k = Math.min(user.scale, Math.sqrt(3.7e6 / (canvas.width * canvas.height)));
  W = Math.max(16, Math.round(canvas.width * k)); H = Math.max(16, Math.round(canvas.height * k));
  for (const t of [baked, hdr, ldr, ...chain]) t && t.free();
  baked = target(W, H, 4, gl.RGBA32F, gl.FLOAT, floatLinear ? gl.LINEAR : gl.NEAREST);
  hdr = target(W, H, 1, gl.RGBA16F, gl.HALF_FLOAT, gl.LINEAR);
  ldr = target(W, H, 1, gl.RGBA8, gl.UNSIGNED_BYTE, gl.LINEAR);
  chain = [];
  for (let i = 0, w = W, h = H; i < 6; i++) { w = Math.max(2, w >> 1); h = Math.max(2, h >> 1); chain.push(target(w, h, 1, gl.RGBA16F, gl.HALF_FLOAT, gl.LINEAR)); }
  gl.disable(gl.BLEND);
  draw(P.bake, baked.fb, W, H, { aspect: W / H, dist: S.distance, tilt: rad(S.tilt), roll: rad(S.roll), fov: rad(S.fov), outer: S.outer, center: [S.x, S.y] });
}

const pointer = { x: 0, y: 0, sx: 0, sy: 0 };
addEventListener('mousemove', e => { pointer.x = e.clientX / innerWidth - 0.5; pointer.y = 0.5 - e.clientY / innerHeight; });

function frame(t, dt) {
  const ease = 1 - Math.exp(-dt * 1.6);
  pointer.sx += (pointer.x - pointer.sx) * ease; pointer.sy += (pointer.y - pointer.sy) * ease;
  const m = floatLinear ? 1 : 0; // without smooth lookups it would tremble
  const shift = [m * (Math.sin(t * 0.041) * 0.006 + pointer.sx * 0.022 * user.parallax), m * (Math.sin(t * 0.033 + 1) * 0.006 + pointer.sy * 0.022 * user.parallax)];
  const zoom = 1 - m * 0.018 * (0.5 + 0.5 * Math.sin(t * 0.027));
  const [h0, h1, h2, hs] = baked.tex;
  draw(P.scene, hdr.fb, W, H, {
    h0, h1, h2, hs, noise: noiseTex, far: far.tex[0], time: t, aspect: W / H, shift, zoom, center: [S.x, S.y],
    inner: S.inner, outer: S.outer, thick: S.thickness, dens: S.density, spin: S.spin, beam: S.beaming, spiral: Math.round(S.spiral * 4) / 4, streaks: S.streaks,
    clumps: S.clumps, gaps: S.gaps, glow: S.glow, heat: user.heat, starAmt: S.stars, nebAmt: S.nebula, jets: S.jets, planet: S.planet,
    dist: S.distance, tilt: rad(S.tilt), roll: rad(S.roll), fov: rad(S.fov),
    r0: linear(S.ramp[0]), r1: linear(S.ramp[1]), r2: linear(S.ramp[2]), r3: linear(S.ramp[3]),
    starTint: linear(S.starTint), jetCol: linear(S.jetColor), planetCol: linear(S.planetColor),
  });
  let from = hdr;
  chain.forEach((c, i) => { draw(P.down, c.fb, c.w, c.h, { t: from.tex[0], px: [1 / from.w, 1 / from.h], first: i ? 0 : 1 }); from = c; });
  gl.enable(gl.BLEND); gl.blendFunc(gl.ONE, gl.ONE);
  for (let i = chain.length - 1; i > 0; i--) draw(P.up, chain[i - 1].fb, chain[i - 1].w, chain[i - 1].h, { t: chain[i].tex[0], px: [1 / chain[i].w, 1 / chain[i].h], gain: 0.62 });
  gl.disable(gl.BLEND);
  draw(P.tone, ldr.fb, W, H, { t: hdr.tex[0], b: chain[0].tex[0], ex: S.exposure * user.brightness, bl: 0.30 * S.bloom });
  draw(P.fxaa, null, canvas.width, canvas.height, { t: ldr.tex[0], px: [1 / W, 1 / H], time: t % 7 });
}

let t = +(q.get('t') || 20), last = 0, due = 0, dirty = true;
function loop(now) {
  requestAnimationFrame(loop);
  if (paused || document.hidden || gl.isContextLost()) { last = now; return; }
  const gap = 1000 / Math.max(5, fpsLimit);
  if (now < due - 1) return;
  due = Math.max(due + gap, now);
  if (dirty) { dirty = false; resize(); }
  // After a pause it goes on from where it was, without a jump.
  const dt = Math.min(0.1, (now - last) / 1000); last = now;
  t += dt * user.speed;
  frame(t, dt);
}

// Wallpaper Engine tells the page about the user's settings through this object.
window.wallpaperPropertyListener = {
  applyUserProperties(p) {
    const num = (k, d = 1) => { if (p[k]) user[k === 'quality' ? 'scale' : k] = +p[k].value / d; };
    num('speed', 100); num('brightness', 100); num('parallax', 100); num('heat', 100);
    if (p.quality) { user.scale = +p.quality.value; dirty = true; }
  },
  applyGeneralProperties(p) { if (p.fps) fpsLimit = p.fps; },
  setPaused(v) { paused = v; },
};
addEventListener('resize', () => { dirty = true; });
canvas.addEventListener('webglcontextlost', e => e.preventDefault());
canvas.addEventListener('webglcontextrestored', () => { baked = hdr = ldr = null; chain = []; setup(); dirty = true; });

try { setup(); } catch (e) { return giveUp(e.message); }
if (q.has('still')) { resize(); frame(t, 0); window.READY = true; window.step = (s, dt = 0) => frame(s, dt); }
else requestAnimationFrame(loop);
})();
