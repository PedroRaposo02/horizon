// A moon that broke apart. The moon itself stays still, its core beats like a heart and throws sparks; the stones float
// on, the large ones slowly, the small ones more, each its own way, and the dust between them streams out to the left.
const SHATTER = `
const vec2 K=vec2(.46,.11);
float beat(float x){ return .62*soft(vec2(x*.42,2.))+.30*soft(vec2(x*1.3,7.))+.16*soft(vec2(x*4.1,11.)); } // 0 to about 1
vec3 scene(vec2 uv,vec2 s){
  vec3 t=texture(there,uv).rgb; vec2 d=s-K; float l=length(d), moon=smoothstep(.10,.60,t.r), b=beat(time), late=beat(time-l*1.1); // the light needs a moment to travel
  // Dust: carried away from the core, and never at the moon's edge
  float free=smoothstep(.02,.22,length(s-vec2(.62,.08))-.77); vec2 n=vec2(soft(s*2.1+vec2(time*.06,0.)),soft(s*2.1+vec2(5.,-time*.055)))-.5, go=(vec2(-.11,.012)+n*.07)*free;
  float x=fract(time/18.), y=fract(x+.5); vec3 c=blend(texture(back,uv-go*(x-.5)*glide).rgb,texture(back,uv-go*(y-.5)*glide).rgb,abs(2.*x-1.));
  // Only what the core lights beats with it: the red part. The sunlit rock keeps its light.
  float red=smoothstep(.03,.30,(c.r-c.b*.75-c.g*.25)/(c.r+.06)), fire=smoothstep(.25,.75,c.r)*red*moon, run=soft(s*9.+vec2(-time*.30,time*.16))*.6+soft(s*21.+vec2(time*.35,-time*.55))*.4;
  c=dim(c,mix(1.,(.52+.80*late)*mix(1.,.55+.95*run,fire)*mix(.72+.60*soft(s*3.+vec2(time*.22,0.)),1.,moon),red),vec3(.95,.25,.28));
  c=over(c,min(vec3(1.,.32,.34)*b*b*(.20*exp(-l*5.)+.07*exp(-l*1.9))*mix(1.,.35,moon*(1.-red)),1.));
  c=over(c,sliding(sky,uv,s,vec2(.07,-.02))*(1.-moon)*(1.-smoothstep(.05,.45,c.r)));
  // The stones: two layers, each carried by its own smooth field, so they pass in front of one another.
  for(int k=0;k<2;k++){ float w=k==0?1.:1.55, f=k==0?1.5:2.7; vec2 g=vec2(soft(s*f+vec2(time*.040*w,1.+float(k)*9.)),soft(s*f+vec2(8.,time*.036*w+float(k)*5.)))-.5;
    vec2 q=uv+(g*.070*w+vec2(sin(time*W(.052*w)+float(k)*2.),cos(time*W(.041*w)))*.013*w)*glide; vec3 m=texture(there,q).rgb; float a=smoothstep(.04,.80,k==0?m.g:m.b); if(a<.004) continue;
    vec3 r=k==0?texture(big,q).rgb:texture(small,q).rgb; float rr=smoothstep(.05,.35,(r.r-r.b)/(r.r+.05)); r=dim(r,mix(1.,.60+.72*late,rr),vec3(.95,.4,.4)); c=c*(1.-a)+r; }
  // Sparks out of the core, cooling on their way
  float out_=exp(-l*1.5)*smoothstep(.62,.20,s.x)+.10; c=over(c,min((vec3(1.,.42,.34)*motes(s,vec2(-.030,.006))*1.1+vec3(1.,.30,.30)*motes(s+5.3,vec2(-.019,-.008))*.8)*out_*(.5+late),1.)); return c; }`;
window.SCENE = { drift: .6, glsl: SHATTER, left: { glsl: SHATTER } };
