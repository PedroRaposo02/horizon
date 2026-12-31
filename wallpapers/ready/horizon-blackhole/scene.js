// Eight pictures of the gas, three seconds apart, and a map of how it moves. Between two of them the gas of the first is
// carried forward and that of the second backward, so that both show it in the same place: real movement, not a fade.
// On two displays: a frozen world on the laptop, and the thread of gas that the hole draws from it.
const GAS = `
vec2 along(vec2 p,vec4 f,float t){ // follow the stream around its bend: f.w says how fast it turns
  float a=f.w*t, k=a*a<1e-4?1.:sin(a)/a, n=a*a<1e-4?a*.5:(1.-cos(a))/a; return p+t*(f.xy*k+vec2(-f.y,f.x)*n)*glide; }
vec3 gas(vec2 uv,vec2 s){
  vec4 f=texture(flow,uv); vec3 g;
  if(f.z<.002&&dot(f.xy,f.xy)<1e-8) g=mix(texture(now,uv).rgb,texture(next,uv).rgb,mixAt);
  else { // mixed as light and not as paint, or bright threads would turn grey halfway
    vec3 a=texture(now,along(uv,f,-mixAt*3.)).rgb, b=texture(next,along(uv,f,(1.-mixAt)*3.)).rgb;
    a/=1.10-a; b/=1.10-b; g=mix(a,b,mixAt); g*=1.10/(1.+g);
    // Between a white and a dark picture lies amber, and not grey.
    float l=dot(g,vec3(.3,.55,.15)); g=mix(g*vec3(1.08,.89,.66),g,max(smoothstep(.74,.96,l),smoothstep(.16,.50,g.r-g.b))); }
  // Waves of heat that run with the stream, and a slow breath of the whole.
  vec2 c=s-vec2(.20,.20), q=mat2(.966,.259,-.259,.966)*c; float r=length(c), a=atan(c.y,c.x);
  float band=max(smoothstep(.12,.02,q.y)*smoothstep(-.42,-.30,q.y),smoothstep(.95,1.25,r)); // in front it runs straight, above and below it runs around
  float h1=band>0.?soft(vec2(q.x*1.7-time*.40,q.y*6.))*.55+soft(vec2(q.x*4.2-time*.80,q.y*13.+4.))*.45:0., h2=band<1.?soft(vec2(a*2.3+time*.42,r*6.5))*.55+soft(vec2(a*5.5+time*.85,r*16.+7.))*.45:0.;
  float k=1.+f.z*(1.15*(mix(h2,h1,band)-.44)+.04*sin(time*W(.55))); k=mix(k,max(k,1.),smoothstep(.45,.80,min(g.g,g.b*1.25))); g*=k<1.?pow(vec3(max(k,.3)),vec3(.75,1.25,2.1)):pow(vec3(k),vec3(1.,.9,.7)); // cooler gas is redder, not greyer
  // The sky slides around the hole, as it would for someone in orbit: two copies take turns. The small moon stays.
  float keep=smoothstep(.09,.22,distance(s,vec2(-.93,-.46))); vec3 sk=sliding(sky,uv,s,vec2(c.y,-c.x)/max(r,.5)*.19*keep);
  float open=1.-smoothstep(.04,.55,f.z); if(r<.52) open*=smoothstep(.47,.52,r);
  sk+=vec3(1.,.62,.30)*motes(s,vec2(.034,-.010))+vec3(.85,.92,1.)*meteor(s);
  return over(g,min(sk,1.)*open); }`;
window.SCENE = {
  series: ['gas', 8, 3],
  second: { at: [-2.88, -0.40], size: 0.30, solid: true },
  link: { from: [-2.80, -0.375], to: [-0.86, 0.03], slopes: [0.02, -0.30], width: [0.045, 0.150], repeat: 0.55, speed: 0.022, light: 1.0, fade: 0.70 },
  glsl: GAS + `
vec3 scene(vec2 uv,vec2 s){ vec3 g=gas(uv,s);
#if TWO
  g=over(g,stream(s));
#endif
  return g; }`,
  left: { series: ['gas', 8, 3], glsl: GAS + `vec3 scene(vec2 uv,vec2 s){ return second(over(gas(uv,s),stream(s)),s); }` },
};
