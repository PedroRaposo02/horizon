// Eight pictures of the galaxy, an eighth of half a turn apart. Between two of them the first is turned on in the plane of
// the disk and the second turned back, so that both show each arm in the same place, with its real thickness.
// On two displays: a small companion on the laptop, and the stars that the big one pulls out of it.
const NIGHT = `
vec3 night(vec2 uv,vec2 s){ // the stars behind move a little against the galaxy
  float keep=smoothstep(.12,.34,min(distance(s,vec2(1.36,.30)),distance(s,vec2(-.97,.05)))); return min(sliding(sky,uv,s,vec2(-.18,.05)*keep)+vec3(.72,.84,1.)*motes(s,vec2(-.022,.007))+vec3(.85,.92,1.)*meteor(s),1.); }`;
window.SCENE = {
  second: { at: [-2.90, -0.40], size: 0.33 },
  link: { from: [-2.84, -0.385], to: [-0.80, 0.02], slopes: [0.16, 0.12], width: [0.10, 0.22], repeat: 0.38, speed: 0.0032, light: 1.0, fade: 0.62 },
  series: ['gal', 8, 28.125],
  glsl: NIGHT + `
// The same lens as in bake/scenes/galaxy.js: 16 away, 30 degrees up, .285 wide.
const vec2 C=vec2(.20,.03); const mat2 M=mat2(.939693,.342020,-.342020,.939693); const vec3 RO=vec3(0.,8.,-13.856406), F=vec3(0.,-.5,.866025), UP=vec3(0.,.866025,.5);
vec2 back(vec2 p){ vec3 v=vec3(p.x,0.,p.y)-RO; return ((vec2(v.x,dot(v,UP))/dot(v,F)/.285)*M+C-sky_)*glide+.5; }
vec3 scene(vec2 uv,vec2 s0){
  vec3 bg=night(uv,s0), g=vec3(0.); vec2 s=M*(s0-C); vec3 rd=F+(vec3(s.x,0.,0.)+s.y*UP)*.285;
  if(rd.y<-.02){ vec2 p=(RO+rd*(-RO.y/rd.y)).xz; if(dot(p,p)<46.){ const float A=.3926991; vec2 a=back(rot(mixAt*A)*p), b=back(rot((mixAt-1.)*A)*p); g=blend(texture(now,a).rgb,texture(next,b).rgb,mixAt);
      vec2 q=rot(time*W(.0139626))*p; g=mix(g,flicker(g,mix(textureLod(now,a,3.5).rgb,textureLod(next,b,3.5).rgb,mixAt)*1.15,q*22.),smoothstep(.55,1.2,length(p))); g*=.84+.36*soft(vec2(length(p)*1.7-time*.20,3.));
      // Now and then a star at its end outshines the others.
      for(int k=0;k<2;k++){ float T=k==0?11.:17., w=time/T+float(k)*.43, i=floor(w), b=fract(w)*T, h=hash(vec2(i,k*7+1)), j=hash(vec2(i,k*7+2)); if(b<4.5){ vec2 at=vec2(cos(h*6.283),sin(h*6.283))*(1.1+2.4*j); float d=length(q-at); g+=vec3(.75,.88,1.)*smoothstep(0.,.18,b)*exp(-b*.95)*(exp(-d*d*700.)*1.5+exp(-d*11.)*.45); } } } }
  float d=length(s*vec2(1.,1.15)); g=over(min(g,1.),min(vec3(1.,.84,.62)*(exp(-d*d*420.)*.55+exp(-d*13.)*.22)*(.92+.12*sin(time*W(.45))),1.)); g=over(g,bg*(1.-smoothstep(.02,.26,dot(g,vec3(.33)))));
#if TWO
  g=over(g,stream(s0));
#endif
  return g; }`,
  left: { glsl: NIGHT + `vec3 scene(vec2 uv,vec2 s){ return second(over(night(uv,s),stream(s)),s); }` },
};
