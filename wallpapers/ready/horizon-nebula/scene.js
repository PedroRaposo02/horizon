// One picture of the clouds, how far away each part is, and the stars behind. Near clouds move more than far ones when
// the view sways, and all of them drift in slow eddies. On two displays: young stars in a shell, and a veil of dust.
const CLOUDS = `
vec3 cloudy(vec2 uv,vec2 s){
  vec2 go=vec2(sin(time*W(.045))*.107,.7*sin(time*W(.031)+1.)*.06)+sway*1.6; vec4 m=texture(far,uv); float z=max(m.x,2.2);
  vec2 w=m.zw*vec2(.027,.015)*smoothstep(.0,.35,abs((uv.x-.5)/glide.x+sky_.x+1.79)), p=uv+go/z*1.6*glide; float x=fract(time/18.), y=fract(x+.5);
  vec3 c=mix(texture(clouds,p-w*glide*(x-.5)).rgb,texture(clouds,p-w*glide*(y-.5)).rgb,abs(2.*x-1.));
  // Light that spreads from the newborn star through the clouds, and slow glimmers deep inside them.
  float d=length(s-vec2(.309,.308)); float w1=soft(vec2(d*3.2-time*.34,atan(s.y-.308,abs(s.x-.309))*1.3)), w2=soft(s*2.3+vec2(time*.11,-time*.07)); c*=.74+.62*w1*exp(-d*.35)+.30*w2;
  vec3 sk=sliding(sky,uv+go*.10*glide,s,vec2(.20,.06))*(1.-m.y*.80)+vec3(.86,.74,1.)*motes(s,vec2(.024,.008))+vec3(.9,.9,1.)*meteor(s)*(1.-m.y*.7);
  return over(c,min(sk,1.)); }`;
window.SCENE = {
  drift: 0,
  second: { at: [-2.90, -0.40], size: 0.30 },
  link: { from: [-2.80, -0.40], to: [-0.72, -0.10], slopes: [0.02, 0.20], width: [0.12, 0.24], repeat: 0.36, speed: 0.0045, light: 0.95, fade: 0.60 },
  glsl: CLOUDS + `
vec3 sun(vec2 s,vec2 at,float b){ vec2 c=s-at; float l=length(c); if(l>1.2) return vec3(0.); float r=exp(-abs(c.x)*190.)*exp(-abs(c.y)*8.)+exp(-abs(c.y)*190.)*exp(-abs(c.x)*8.);
  return vec3(1.,.86,.97)*min(b*(exp(-l*l*9000.)*1.5+exp(-l*42.)*.55+r*.62+exp(-l*8.)*.10),1.); }
vec3 scene(vec2 uv,vec2 s){
  vec3 c=cloudy(uv,s); vec2 o=(vec2(sin(time*W(.045))*.107,.7*sin(time*W(.031)+1.)*.06)+sway*1.6)*1.6;
  c=over(c,sun(s+o/6.2,vec2(.309,.308),.84+.20*sin(time*W(.7))*sin(time*W(1.9)+1.))); c=over(c,sun(s+o/8.6,vec2(-.517,-.468),.42+.13*sin(time*W(.9)+2.)*sin(time*W(2.3))));
#if TWO
  c=over(c,stream(s));
#endif
  return c; }`,
  left: { glsl: CLOUDS + `vec3 scene(vec2 uv,vec2 s){ return second(over(cloudy(uv,s)*.8,stream(s)),s); }` },
};
