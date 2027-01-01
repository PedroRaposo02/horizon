// A great comet. Both tails stream away from the head without end: the blue one fast and waving, the golden one slowly.
// Knots of light run down the threads, the head breathes, and dust drifts off behind it.
const COMET = `
const vec2 HEAD=vec2(.86,.34);
const vec2 ahead=vec2(-.97963,-.20082);
vec3 scene(vec2 uv,vec2 s){
  vec2 d=s-HEAD; float l=length(d); vec3 c=texture(head,uv).rgb; float b=.55*soft(vec2(time*.5,3.))+.30*soft(vec2(time*1.7,8.)); c=dim(c,mix(1.,.78+.42*b,smoothstep(.9,.05,l)),vec3(.7,.85,1.));
  // The blue tail. Waves travel down it and grow; the threads move along themselves, so nothing doubles.
  float a=max(dot(d,ahead),0.), v=d.x*ahead.y-d.y*ahead.x; vec2 side=vec2(ahead.y,-ahead.x), fan=ahead+side*v/max(a+.26,.26);
  float far=smoothstep(.15,2.2,a), wave=(soft(vec2(a*2.6-time*.34,v*1.5))-.5)*.075*far+(soft(vec2(a*6.5-time*.80,v*4.+3.))-.5)*.022*far;
  float x=fract(time/9.), y=fract(x+.5), run=.20*smoothstep(0.,.7,a); vec2 p=uv+side*wave*glide;
  vec3 g=blend(texture(gas,p-fan*run*(x-.5)*glide).rgb,texture(gas,p-fan*run*(y-.5)*glide).rgb,abs(2.*x-1.)); float lane=v/(.03+.10*a);
  float knots=soft(vec2(a*2.3-time*.30,lane*.9))*.55+soft(vec2(a*5.5-time*.66,lane*2.3+4.))*.45; g=dim(g,mix(1.,.46+1.16*knots,smoothstep(.02,.5,a)),vec3(.25,.65,.95));
  // The golden tail: heavy dust, bent, slower
  float e=max(-d.x,0.), slope=.06+.144*e; vec2 w=normalize(vec2(-1.,(d.y+.06*e+.072*e*e)/max(e+.09,.09)-slope)); float u=fract(time/21.), z=fract(u+.5), go=.17*smoothstep(0.,.8,e);
  vec2 n=vec2(0.,soft(s*1.7+vec2(time*.10,2.))-.5)*.030*smoothstep(.3,2.,e); vec3 h=blend(texture(dust,uv+(n-w*go*(u-.5))*glide).rgb,texture(dust,uv+(n-w*go*(z-.5))*glide).rgb,abs(2.*u-1.));
  float k=(d.y+.06*e+.072*e*e)/(.05+.30*e), puff=soft(vec2(e*1.7-time*.13,k*1.6))*.6+soft(vec2(e*4.2-time*.27,k*4.+6.))*.4; h=dim(h,mix(1.,.64+.84*puff,smoothstep(.02,.5,e)),vec3(.95,.84,.66));
  vec3 tail=over(g,h), all_=over(c,tail); all_=over(all_,sliding(sky,uv,s,vec2(.14,.03))*(1.-smoothstep(.05,.55,dot(all_,vec3(.4)))));
  float in_=smoothstep(1.3,.2,abs(k+.1))*smoothstep(.05,.3,e); all_=over(all_,stars(grains,uv,s+9.)*.85);
  all_=over(all_,min(vec3(1.,.80,.55)*motes(s,vec2(-.085,-.020))*in_*.9+vec3(.70,.90,1.)*motes(s+3.1,vec2(-.15,-.031))*exp(-lane*lane*.6)*smoothstep(.05,.4,a),1.));
  return all_; }`;
window.SCENE = { drift: .6, glsl: COMET, left: { glsl: COMET } };
