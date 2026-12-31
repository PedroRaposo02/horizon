// The disk is one picture, turned in its own plane: the inside fast, the outside slowly, as gravity would have it. It
// would wind up for ever, so two copies take turns. Three young planets run in the gaps that they have swept.
const DISK = `
const vec2 C=vec2(.36,.02); const vec3 LENS=vec3(15.,.349066,.300); const mat2 M=mat2(.974370,-.224951,.224951,.974370); // the same as in bake/scenes/starbirth.js
const vec3 RO=vec3(0.,5.130302,-14.095389), F=vec3(0.,-.342020,.939693), UP=vec3(0.,.939693,.342020);
bool plane(vec2 s,out vec2 p){ vec2 q=M*(s-C); vec3 rd=F+(vec3(q.x,0.,0.)+q.y*UP)*LENS.z; p=vec2(0.); if(rd.y>-.012) return false; p=(RO+rd*(-RO.y/rd.y)).xz; return dot(p,p)<56.; }
vec2 back(vec2 p){ vec3 v=vec3(p.x,0.,p.y)-RO; return (vec2(v.x,dot(v,UP))/dot(v,F)/LENS.z)*M+C; }
vec2 at_(vec2 s){ return (s-sky_)*glide+.5; }
vec3 scene(vec2 uv,vec2 s){
  vec2 p; vec3 c=vec3(0.); vec2 d=s-C; float l=length(d), cov=0.;
#if !LEFT
  if(plane(s,p)){ float r=length(p), om=.62*pow(max(r,.75),-1.5); float x=fract(time/14.4), y=fract(x+.5); vec2 a=back(rot(om*(x-.5)*14.4)*p), b=back(rot(om*(y-.5)*14.4)*p); float k=abs(2.*x-1.);
    c=blend(texture(disk,at_(a)).rgb,texture(disk,at_(b)).rgb,k); cov=mix(texture(cover,at_(a)).r,texture(cover,at_(b)).r,k);
    float t=atan(p.y,p.x); c*=.95+.42*soft(vec2(r*4.-time*.55,2.))+.36*soft(rot(-time*.10)*p*1.6); }
  // The planets, and the little clouds that fall in on them.
  for(int j=0;j<3;j++){ float R=j==0?2.05:j==1?3.25:4.55, w=j==0?W(.2112):j==1?W(.1058):W(.0639), a=time*w+float(j)*2.4+.6; vec2 P=R*vec2(cos(a),-sin(a)), q=back(P), e=M*(s-q); float n=length(e*vec2(1.,2.3)), m=length(e), z=1.+P.y*-.05; float g=j==1?1.25:1.;
    c=over(c,min(mix(vec3(1.,.70,.42),vec3(.55,1.,.95),j==1?.75:.10)*g*z*(exp(-m*m*17000.)*1.6+exp(-m*48.)*.50+exp(-n*13.)*.16*(.7+.5*sin(time*W(1.1+.3*float(j))+R))),1.)); }
#endif
  vec3 sk=sliding(sky,uv,s,vec2(.10,.05)); sk*=.78+.44*soft(s*1.9+vec2(time*.10,-time*.07)); sk*=1.-smoothstep(.02,.9,cov)*.96; sk+=vec3(1.,.72,.45)*motes(s,vec2(.022,.012))+vec3(.85,1.,.97)*meteor(s); c=over(c,min(sk,1.));
#if !LEFT
  // The jets: bright knots run outward. And the star, that flickers as it feeds.
  vec2 q=M*d; vec3 j=texture(jets,uv+vec2(soft(vec2(q.y*3.-sign(q.y)*time*.5,1.))-.5,0.)*M*.020*min(abs(q.y)*1.5,1.)*glide).rgb; float run=soft(vec2(abs(q.y)*5.5-time*.95,3.))*.6+soft(vec2(abs(q.y)*13.-time*1.9,8.))*.4; j*=mix(1.,.45+1.15*run,smoothstep(.04,.16,abs(q.y)));
  c=over(c,min(j,1.)); c=over(c,min(vec3(1.,.90,.74)*(exp(-l*l*2600.)*.8+exp(-l*15.)*.34+exp(-l*3.6)*.07)*(.86+.30*soft(vec2(time*1.3,4.))),1.));
#endif
  return c; }`;
window.SCENE = { drift: .7, glsl: DISK, left: { glsl: DISK } };
