// The gas moves as in the black hole: eight pictures, three seconds apart, carried along by a map of its movement. The
// jets are a strip of gas that runs outward; one reaches over to the laptop and ends there in a cloud.
const JETS = `
const vec2 C=vec2(.485,.136); const vec2 TO=vec2(-.98306,-.18327); // from the hole to where the jet ends
vec3 gasAt(float a,float v,float n){ return textureGrad(strip,vec2(fract(a),v*.5+.5),vec2(dFdx(n),0.),vec2(0.,dFdy(v)*.5)).rgb; }
vec3 fired(vec2 s,out float near){
  vec2 d=s-C; float al=dot(d,TO), a=abs(al), v=d.x*TO.y-d.y*TO.x; near=0.; if(a<.02) return vec3(0.); v+=(soft(vec2(a*1.7-time*.16,al>0.?1.:6.))-.5)*.055*a;
  float w=.045+.165*a/(1.+.20*a), y=v/w; if(abs(y)>1.) return vec3(0.); float u=a*.30, q=a*.62; vec3 c=gasAt(u-time*W(.0)-fract(time/15.),y,u)*1.0; c=over(c,gasAt(q-fract(time/9.)+.4,y*.80,q)*.55);
  float k=smoothstep(.03,.16,a)*(al>0.?exp(-a*.20):exp(-a*.75)*.62); c=mix(c*vec3(1.,.42,.36),c,smoothstep(1.7,.2,a)); c*=k; if(al<0.) c*=vec3(1.,.52,.46); near=exp(-y*y*3.); return min(c*(1.05+.6*soft(vec2(a*4.-time*1.6,5.))),1.); }
vec2 along(vec2 p,vec4 f,float t){ float a=f.w*t, k=a*a<1e-4?1.:sin(a)/a, n=a*a<1e-4?a*.5:(1.-cos(a))/a; return p+t*(f.xy*k+vec2(-f.y,f.x)*n)*glide; }`;
window.SCENE = {
  series: ['gas', 8, 3],
  glsl: JETS + `
vec3 scene(vec2 uv,vec2 s){
  vec4 f=texture(flow,uv); vec2 d=s-C; float l=length(d); vec3 g=blend(texture(now,along(uv,f,-mixAt*3.)).rgb,texture(next,along(uv,f,(1.-mixAt)*3.)).rgb,mixAt);
  // Waves of heat that run around in the plane of the disk, faster further in.
  vec2 dp=rot(1.291544)*d; dp.y/=.36; float r=length(dp); vec2 e1=rot(time*.55)*dp/max(r,.01), e2=rot(time*.30)*dp/max(r,.01); float far=smoothstep(.22,.50,r), h=mix(soft(e1*1.6+r*15.)*.55+soft(e1*3.1+r*37.+7.)*.45,soft(e2*1.6+r*15.)*.55+soft(e2*3.1+r*37.+7.)*.45,far), k=1.+f.z*.95*(h-.47); g=k<1.?dim(g,k,vec3(.85,.35,.25)):min(g*vec3(k,1.+(k-1.)*.8,1.+(k-1.)*.8),1.);
  float near; vec3 j=fired(s,near); float front=dot(d,TO)>0.?1.:1.-f.z; g=over(g,j*front);
  // The core outshines everything, and never evenly.
  float beat=.80+.34*soft(vec2(time*.9,2.))+.10*sin(time*W(.5)); vec2 e=vec2(dot(d,TO),d.x*TO.y-d.y*TO.x); float hole=smoothstep(.085,.135,length((d+vec2(.010,-.008))*vec2(1.15,.80)));
  float gl=length(d-vec2(.055,.17)); g=over(g,min((vec3(1.,.36,.30)*(exp(-gl*5.2)*.34+exp(-l*4.2)*.12)+vec3(1.,.13,.11)*exp(-gl*1.7)*.13)*beat*mix(.12,1.,hole)+vec3(1.,.62,.52)*beat*exp(-abs(e.y)*230.)*exp(-abs(e.x)*3.2)*.45*step(0.,e.x),1.));
  vec3 sk=sliding(sky,uv,s,vec2(d.y,-d.x)/max(l,.5)*.12)*(1.-smoothstep(.04,.5,f.z))*smoothstep(.10,.13,l); sk+=vec3(1.,.50,.36)*motes(s,vec2(-.030,-.006))+vec3(1.,.88,.84)*meteor(s); return over(g,min(sk,1.)*(1.-smoothstep(.05,.4,g.r)*.8)); }`,
  left: { glsl: JETS + `
vec3 scene(vec2 uv,vec2 s){
  // The cloud boils outward from the hot spot where the jet runs into the thin gas between the galaxies.
  vec2 hs=vec2(-3.12,-.545), d=s-hs; float l=length(d*vec2(.8,1.3)); vec2 n=vec2(soft(s*3.3+vec2(time*.12,0.)),soft(s*3.3+vec2(5.,-time*.11)))-.5, n2=vec2(soft(s*8.+vec2(-time*.2,3.)),soft(s*8.+vec2(8.,time*.19)))-.5; vec3 c=texture(lobe,uv-(n*.095+n2*.022+d*.030*sin(time*W(.24)))*glide).rgb; c*=.62+.80*soft(vec2(l*5.-time*.45,6.)+d/max(length(d),.01)*vec2(.4,1.2));
  float near; vec3 j=fired(s,near)*smoothstep(-3.35,-2.75,s.x); c=over(c,j); c=over(c,min(vec3(1.,.60,.46)*(exp(-l*l*160.)*.42+exp(-l*9.)*.22)*(.75+.55*soft(vec2(time*1.1,8.))),1.));
  vec3 sk=sliding(sky,uv,s,vec2(.02,.12))*(1.-smoothstep(.06,.4,c.r))+vec3(1.,.50,.36)*motes(s,vec2(-.030,-.006))+vec3(1.,.88,.84)*meteor(s); return over(c,min(sk,1.)); }` },
};
