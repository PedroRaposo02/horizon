// Six pictures of the boiling star, ten seconds apart, that melt into each other as light. On top of that its glow
// crawls over the surface, the lawn of fire along the edge flickers and the threads carry bright gas up and down.
const STAR = `
const vec2 C=vec2(.10,-5.62); const float R=5.80;
vec3 scene(vec2 uv,vec2 s){
  vec2 p=s-C; float l=length(p), h=l-R, u=atan(p.x,p.y)*R, on=smoothstep(.004,-.004,h), H=max(h,0.); vec2 up=p/l, side=vec2(up.y,-up.x);
  // Outside, the fire sways like flames; inside, the surface creeps. Nothing moves at the edge itself.
  float a=soft(vec2(u*5.+time*.35,H*7.-time*.75))-.5, b=soft(vec2(u*13.-time*.5,H*16.-time*1.5+9.))-.5; vec2 w=(1.-on)*(side*(a*.040+b*.010)+up*b*.012)*smoothstep(0.,.10,H);
  vec2 g1=vec2(soft(s*5.5+vec2(time*.09,0.)),soft(s*5.5+vec2(7.,-time*.08)))-.5; w+=on*g1*.030*smoothstep(0.,-.10,h);
  vec2 q=uv+w*glide; vec3 c=blend(texture(now,q).rgb,texture(next,q).rgb,mixAt);
  float hot=soft(s*8.+vec2(-time*.16,time*.13))*.55+soft(s*19.+vec2(time*.31,time*.22))*.45, flame=soft(vec2(u*9.,H*9.-time*1.15))*.5+soft(vec2(u*27.,H*22.-time*2.3))*.5, run=soft(vec2(u*3.,H*6.-time*.55));
  float k=mix(.62+.80*mix(flame,run,smoothstep(.02,.14,H)),.70+.64*hot,on); c=k<1.?pow(max(c,1e-4),vec3(1.)+(1.-k)*vec3(.35,.75,1.0)):min(c*vec3(k,1.+(k-1.)*1.25,1.+(k-1.)*1.2),1.);
  // A flare now and then: a patch lights up, and its light runs along the edge.
  for(int j=0;j<2;j++){ float T=j==0?13.:21., f=time/T+float(j)*.43, i=floor(f), t=fract(f)*T; if(t>5.) continue; float r1=hash(vec2(i,j*7+1)), r2=hash(vec2(i,j*7+2)); vec2 at=C+(R-.10-.42*r2)*vec2(sin(mix(-.52,.24,r1)),cos(mix(-.52,.24,r1))); vec2 e=(s-at)*vec2(1.,1.9); float d=length(e+(g1*.10)); float A=smoothstep(0.,.35,t)*exp(-t*.95); c=over(c,min(vec3(1.,.62,.36)*A*(.95*exp(-d*26.)+.30*exp(-d*6.)*(.4+hot)),1.)); }
  vec3 sk=sliding(sky,uv,s,vec2(-.14,-.02))*(1.-on)*(1.-smoothstep(.10,.45,c.r)); sk+=(1.-on)*(vec3(1.,.45,.25)*motes(s,vec2(.012,.040))+vec3(1.,.86,.80)*meteor(s)); return over(c,min(sk,1.)); }`;
window.SCENE = { series: ['surf', 6, 10], drift: .6, glsl: STAR, left: { series: ['surf', 6, 10], glsl: STAR } };
