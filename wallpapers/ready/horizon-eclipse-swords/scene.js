// A huge eclipse over a black floor with a few swords of light. The streams of light run outward from its edge, which
// itself stays still; the stones drift, each its own way; every sword breathes, and now and then one of them flares up.
const ECLIPSE = `
const vec2 C=vec2(.28,-.30); const float R=1.20, HZ=-.34;
vec3 scene(vec2 uv,vec2 s){
  vec2 d=s-C; float l=length(d), h=l-R, H=max(h,0.), up=step(HZ,s.y), solid=smoothstep(.002,-.002,h)*up; vec2 dir=d/max(l,.01); vec3 c;
  if(s.y>HZ){ // outward, and slowly around; nothing moves right at the edge
    vec2 n1=vec2(soft(s*2.4+vec2(time*.07,0.)),soft(s*2.4+vec2(5.,-time*.065)))-.5, go=(dir*.085+vec2(-dir.y,dir.x)*.030)*smoothstep(.0,.22,H)+n1*.045*smoothstep(.02,.25,abs(h)); float keep=smoothstep(0.,.10,s.y-HZ); go*=keep;
    float x=fract(time/16.), y=fract(x+.5); c=blend(texture(back,uv-go*(x-.5)*glide).rgb,texture(back,uv-go*(y-.5)*glide).rgb,abs(2.*x-1.));
    float run=soft(dir*5.+H*4.-time*.22)*.55+soft(dir*11.+vec2(H*9.-time*.55,3.))*.45, k=mix(1.,.62+.78*run,smoothstep(.0,.05,H)); c=dim(c,mix(k,1.,solid),vec3(.95,.5,.2)); }
  else { float dy=HZ-s.y, a=d.x/(dy+.045); vec2 w=vec2((soft(vec2(s.x*3.+2.,s.y*34.+time*.9))-.5)*.020*smoothstep(0.,.25,dy),0.); c=texture(back,uv+w*glide).rgb; c=dim(c,.66+.70*soft(vec2(a*2.1+time*.05,time*.13)),vec3(.95,.5,.2)); }
  // The rim: it burns brighter and weaker along its length, and flares where the light breaks through.
  float fire=soft(dir*6.+vec2(time*.24,-time*.19)), e=exp(-abs(h)*55.)*up; c=over(c,vec3(1.,.62,.30)*e*(.10+.34*fire*fire)*mix(.25,1.,1.-solid)*smoothstep(-.4,.7,dot(dir,vec2(.814,.581))+.25));
  vec2 b=s-(C+R*vec2(.814,.581)); float bl=length(b), beat=.55*soft(vec2(time*.55,2.))+.25*soft(vec2(time*1.5,7.)); c=over(c,min(vec3(1.,.72,.42)*beat*(exp(-bl*15.)*.45+exp(-bl*3.6)*.16)*mix(.07,1.,1.-solid)*mix(.3,1.,up),1.));
  vec3 sk=sliding(sky,uv,s,vec2(.10,-.02))*.62*up*(1.-solid)*(1.-smoothstep(.05,.42,dot(c,vec3(.4,.4,.2)))); c=over(c,sk);
  // The stones: a smooth field carries them, so that each goes its own way and keeps its shape.
  if(s.y>HZ-.02){ vec2 g=vec2(soft(s*1.3+vec2(time*.045,1.)),soft(s*1.3+vec2(8.,time*.040)))-.5; vec2 q=uv+(g*.085+vec2(sin(time*W(.060)),cos(time*W(.047)))*.014)*glide*smoothstep(HZ,HZ+.16,s.y); float t=texture(there,q).r*mix(1.,.45,solid); c=c*(1.-t)+texture(stone,q).rgb*(.80+.30*fire); }
  // The swords: a slow breath, light that climbs the blade, and a flare now and then.
  vec3 w=texture(blades,uv).rgb; float br=.62+.55*soft(vec2(s.x*4.3,time*.22))+.34*soft(vec2(s.x*23.,s.y*8.-time*.75));
  for(int j=0;j<2;j++){ float T=j==0?7.:11., f=time/T+float(j)*.37, i=floor(f), t=fract(f)*T, at=mix(TWO==1?-3.85:-1.75,1.75,hash(vec2(i,j*9+2))); br+=2.1*smoothstep(0.,.5,t)*exp(-t*.85)*exp(-pow((s.x-at)/.085,2.)); }
  c=over(c,min(w*br,1.));
  // Sparks rise, ash sinks.
  float off=1.-solid*.75; c=over(c,min((vec3(1.,.50,.18)*motes(s,vec2(.010,.026))+vec3(.95,.34,.12)*motes(s+5.3,vec2(-.016,-.009))*.7)*off,1.)); 
  float mist=soft(vec2(1.65*s.x-time*.055,s.y*25.+time*.04));
  float fog=exp(-abs(s.y-HZ)*15.)*mist*mist;
  c+=vec3(.13,.074,.035)*fog;
  float k=exp(-abs(h)*130.)*up;
  c*=.52+.22*k;
  c+=vec3(.14,.08,.03)*k*(.41+fire*.48);
  return c; }`;
window.SCENE = { drift: .6, glsl: ECLIPSE, left: { glsl: ECLIPSE } };
