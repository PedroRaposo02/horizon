// The galaxy lies flat in one picture, and here it is seen from the side and turned. Its stars and arms turn as one.
// On two displays: a small companion on the laptop, and the stars that the big one pulls out of it.
const NIGHT = `
vec3 night(vec2 uv,vec2 s){ // the stars behind move a little against the galaxy
  float keep=smoothstep(.12,.34,min(distance(s,vec2(1.36,.30)),distance(s,vec2(-.97,.05)))); return min(sliding(sky,uv,s,vec2(-.18,.05)*keep)+vec3(.72,.84,1.)*motes(s,vec2(-.022,.007))+vec3(.85,.92,1.)*meteor(s),1.); }`;
window.SCENE = {
  second: { at: [-2.90, -0.40], size: 0.33 },
  link: { from: [-2.84, -0.385], to: [-0.80, 0.02], slopes: [0.16, 0.12], width: [0.10, 0.22], repeat: 0.38, speed: 0.0032, light: 1.0, fade: 0.62 },
  glsl: NIGHT + `
vec3 scene(vec2 uv,vec2 s0){
  vec3 bg=night(uv,s0); vec2 s=s0-vec2(.20,.05); float a=radians(-22.),k=radians(24.); s=mat2(cos(a),-sin(a),sin(a),cos(a))*s;
  vec3 ro=6.7*vec3(0.,sin(k),-cos(k)), f=normalize(-ro), up=cross(f,vec3(1,0,0)), rd=normalize(f+(s.x*vec3(1,0,0)+s.y*up)*.52); vec3 g=vec3(0.);
  if(rd.y<-.002){ vec2 p=(ro+rd*(-ro.y/rd.y)).xz; float t=time*W(.014); vec2 q=mat2(cos(t),-sin(t),sin(t),cos(t))*p; if(dot(p,p)<29.){ vec2 a=q/11.+.5; g=texture(disk,a).rgb;
      g=flicker(g,textureLod(disk,a,3.5).rgb*1.15,q*26.); g*=.86+.34*soft(vec2(length(p)*1.7-time*.16,3.));
      // Now and then a star at its end outshines the others.
      for(int k=0;k<2;k++){ float T=k==0?11.:17., w=time/T+float(k)*.43, i=floor(w), b=fract(w)*T, h=hash(vec2(i,k*7+1)), j=hash(vec2(i,k*7+2)); if(b<4.5){ vec2 at=vec2(cos(h*6.283),sin(h*6.283))*(1.1+2.4*j); float d=length(q-at); g+=vec3(.75,.88,1.)*smoothstep(0.,.18,b)*exp(-b*.95)*(exp(-d*d*900.)*1.6+exp(-d*13.)*.55); } } } }
  vec3 c=ro-rd*dot(ro,rd); c.y*=1.45; float d=length(c); vec3 old=vec3(1.,.80,.55)*(.62*exp(-d*3.6)+.05*exp(-d*.9))+vec3(1.,.93,.80)*(.75*exp(-d*d*30.)+.6*exp(-d*d*260.));
  old*=.95+.07*sin(time*W(.45)); g=over(over(min(g,1.),min(old,1.)),bg*(1.-smoothstep(.03,.35,dot(g,vec3(.33)))));
#if TWO
  g=over(g,stream(s0));
#endif
  return g; }`,
  left: { glsl: NIGHT + `vec3 scene(vec2 uv,vec2 s){ return second(over(night(uv,s),stream(s)),s); }` },
};
