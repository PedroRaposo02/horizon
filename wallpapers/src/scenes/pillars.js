// One picture of the towers and the gas behind them, how far away each part is, and the stars. The gas drifts in slow
// eddies, the towers stand; near parts move more than far ones when the view sways. The laptop sees the same valley.
const VALLEY = `
const vec2 SUN=vec2(.381,.294);
vec3 scene(vec2 uv,vec2 s){
  vec2 go=vec2(sin(time*W(.040))*.055,.7*sin(time*W(.029)+1.)*.022)+sway*1.6; vec4 m=texture(far,uv); float z=max(m.x,2.4), behind=smoothstep(5.6,7.8,z);
  vec2 w=m.zw*vec2(.030,.018)*behind, p=uv+go/z*1.5*glide; float x=fract(time/18.), y=fract(x+.5);
  vec3 c=mix(texture(gas,p-w*glide*(x-.5)).rgb,texture(gas,p-w*glide*(y-.5)).rgb,abs(2.*x-1.));
  // The hidden star breathes: waves of light run out through the gas, and rays turn slowly between the towers.
  vec2 d=s-SUN; float l=length(d), wave=soft(vec2(l*3.1-time*.42,0.)+d/max(l,.01)*.8+4.), ray=soft(d/max(l,.01)*4.+vec2(time*.10,-time*.07))*.6+soft(d/max(l,.01)*9.+vec2(-time*.15,time*.12+7.))*.4; float k_;
  k_=mix(.86+.28*soft(vec2(l*2.2-time*.30,3.)),.66+.70*wave*exp(-l*.25)+.16*sin(time*W(.6))*exp(-l*2.),behind); c=dim(c,k_,vec3(.9,.45,.2));
  c=over(c,vec3(1.,.20,.10)*pow(ray,3.)*exp(-l*1.15)*.30);
  float bright=dot(c,vec3(.4,.3,.3)); vec3 sk=sliding(sky,uv+go*.10*glide,s,vec2(.16,.04))*(1.-smoothstep(.55,1.,m.y)*(1.-behind*.35))*(1.-smoothstep(.05,.35,bright));
  // Embers torn off the edges, rising towards the light.
  sk+=vec3(1.,.50,.24)*motes(s,vec2(.020,.034))*1.1+vec3(1.,.85,.75)*meteor(s)*behind; return over(c,min(sk,1.)); }`;
window.SCENE = { drift: 0, glsl: VALLEY, left: { glsl: VALLEY } };
