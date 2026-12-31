// The rings of the wind leave the star for ever: they lie so that each one, grown by one step, falls on the next, and
// two copies one step apart take turns. The two beams turn like those of a lighthouse and light up the threads they pass.
const WIND = `
const vec2 C=vec2(.40,.06); const float STEP=.330694; // from one ring to the next: 2 pi / 19, as a power of e
vec3 scene(vec2 uv,vec2 s){
  vec2 d=s-C; float l=length(d), x=fract(time/8.); vec2 u=(C-sky_)*glide+.5;
  vec3 ring=mix(texture(wind,u+d*glide*exp(-STEP*x)).rgb,texture(wind,u+d*glide*exp(STEP*(1.-x))).rgb,x); ring*=smoothstep(2.6,1.2,l)*(.80+.40*soft(vec2(l*5.-time*.7,8.)+d/max(l,.01)*vec2(.5,1.3)));
  vec2 n1=vec2(soft(s*2.3+vec2(time*.085,0.)),soft(s*2.3+vec2(5.,-time*.080)))-.5, n2=vec2(soft(s*6.+vec2(-time*.15,3.)),soft(s*6.+vec2(8.,time*.14)))-.5;
  vec3 c=texture(cage,uv-(n1*.085+n2*.018)*glide).rgb*(.34+.42*soft(s*2.6+vec2(time*.14,-time*.10)));
  // The beams: a line through the star that turns about its axis, seen from the side.
  float f=time*W(.7854); vec3 ax=normalize(vec3(.366,.822,-.436)), e1=normalize(cross(ax,vec3(0.,0.,1.))), e2=cross(ax,e1), b=ax*.42+(e1*cos(f)+e2*sin(f))*.907; float len=length(b.xy); vec2 dir=b.xy/max(len,.02); float al=dot(d,dir), ac=abs(d.x*dir.y-d.y*dir.x);
  float wd=.010+.085*abs(al)/max(len,.25), beam=exp(-ac*ac/(wd*wd))*smoothstep(.0,.05,abs(al))*exp(-abs(al)*.42)*(.45+.55*len)*(1.+.55*sign(al)*-b.z); beam*=.75+.5*soft(vec2(abs(al)*7.-time*3.,ac*20.));
  float to=pow(abs(b.z),12.); c*=1.+beam*6.5; c=over(c,vec3(.80,.90,1.)*beam*.30);
  c=over(c,min(ring,1.)); c=over(c,min(vec3(.93,.97,1.)*(exp(-l*l*5200.)*1.4+exp(-l*24.)*(.50+.45*to)+exp(-l*5.5)*(.07+.13*to)+(exp(-abs(d.x)*210.)*exp(-abs(d.y)*13.)+exp(-abs(d.y)*210.)*exp(-abs(d.x)*13.))*.45),1.));
  vec3 sk=sliding(sky,uv,s,vec2(.13,.06))*(1.-smoothstep(.06,.45,dot(c,vec3(.33)))); sk+=vec3(.86,.93,1.)*motes(s,vec2(-.026,-.010))+vec3(1.)*meteor(s); return over(c,min(sk,1.)); }`;
window.SCENE = { glsl: WIND, left: { glsl: WIND } };
