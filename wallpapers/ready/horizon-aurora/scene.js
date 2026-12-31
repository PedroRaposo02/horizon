// Six pictures of the curtains, eight seconds apart, that melt into each other, and a shimmer that runs along them.
// On two displays: a cratered moon in their light, and a low ribbon that reaches over to it.
const CURTAINS = `
vec3 curtains(vec2 uv,vec2 s){
  // The curtains sway, the ground below them does not. above: how far this is over the edge of the planet.
  float above=s.y+.355+.10*(s.x+.45)*(s.x+.45), free=smoothstep(.02,.22,above); vec2 u=uv;
  if(free>0.) u.x+=free*glide.x*((soft(vec2(s.x*1.6+time*.13,time*.10))-.5)*.20+(soft(vec2(s.x*4.3-time*.22,time*.19+5.))-.5)*.075);
  vec3 c=mix(texture(now,u).rgb,texture(next,u).rgb,mixAt); float m=smoothstep(.02,.30,max(c.g,c.b)-c.r);
  float x=s.x+s.y*.13, n=soft(vec2(x*6.+time*.26,time*.30))*.5+soft(vec2(x*17.-time*.46,time*.55+9.))*.5; c*=1.+m*(n-.46)*1.25;
  c*=1.+m*.35*smoothstep(.55,1.,soft(vec2(x*.9-time*.24,2.))); // a brighter wave that runs along now and then
  float dark=(1.-m)*free; if(dark>0.) c=mix(c,flicker(c,textureLod(now,u,4.).rgb*1.3,s*37.),dark);
  return over(c,min((vec3(.80,1.,.92)*motes(s,vec2(.020,.007))*.8+vec3(.9,1.,.95)*meteor(s))*smoothstep(0.,.05,above),1.)); }`;
window.SCENE = {
  series: ['light', 6, 8],
  second: { at: [-2.95, -0.38], size: 0.30, solid: true },
  link: { from: [-2.98, -0.36], to: [-0.80, -0.12], slopes: [0.06, 0.16], width: [0.10, 0.20], repeat: 0.40, speed: 0.0030, light: 0.95, fade: 0.55 },
  glsl: CURTAINS + `
vec3 scene(vec2 uv,vec2 s){ vec3 c=curtains(uv,s);
#if TWO
  c=over(c,stream(s));
#endif
  return c; }`,
  left: { series: ['light', 6, 8], glsl: CURTAINS + `vec3 scene(vec2 uv,vec2 s){ return over(second(curtains(uv,s)*.78,s),stream(s)); }` },
};
