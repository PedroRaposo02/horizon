// Spring Petal Canal. One wind moves everything, a little later the further away it is: blossoms, willow, shrubs, her hair
// and skirt, the petals. The water is made here out of a calm picture of what it mirrors; the petals are drawn here too.
// Places are in points of the wide picture (5364 x 1876, y down).
const CANAL = night => `
#define NIGHT ${night ? 1 : 0}
#if LEFT
const vec4 VIEW_=vec4(80.,769.,1921.,1108.), WIL=vec4(1640.,769.,361.,588.);
#else
const vec4 VIEW_=vec4(2031.,0.,3333.,1876.), WIL=vec4(2031.,0.,800.,1360.);
#endif
#define V(a) (floor((a)*7200.+.5)/7200.) // the nearest speed at which the noise picture comes round in one loop
#define V2(a,n) (floor((a)*14400./(n)+.5)*(n)/14400.) // cells a second, so that whole rounds of n cells fit into the loop
float lod=0.;
vec3 N(vec2 p){ return textureLod(grain,p,0.).rgb; }
vec2 in_(vec2 w,vec4 b){ vec2 q=(w-b.xy)/b.zw; return vec2(q.x,1.-q.y); }
bool inside(vec2 q){ return q.x>0.&&q.y>0.&&q.x<1.&&q.y<1.; }
// The wind, 0 to 1. late: seconds until it gets here
float gust(float late){ float t=time-late; return clamp(.48+.24*sin(t*W(.37))+.17*sin(t*W(.83)+1.7)+.11*sin(t*W(1.49)+4.),0.,1.); }
// How far it has carried things by now
float carried(){ return -.24/W(.37)*cos(time*W(.37))-.17/W(.83)*cos(time*W(.83)+1.7)-.11/W(1.49)*cos(time*W(1.49)+4.); }
// One petal: q from its middle, 1 its length. x: how much of it covers, y: 0 at the edge to 1 inside, z: along it
vec3 petal(vec2 q,float soft_){ float y=clamp(q.y,-1.,1.), side=.60*sqrt(max(1.-y*y,0.))*(1.+.34*y), e=min(min(side-abs(q.x),.84+.75*abs(q.x)-q.y),q.y+.99); return vec3(smoothstep(-soft_,soft_,e),smoothstep(0.,.20,e),.5+.5*y); }
const vec3 PINK=${night ? 'vec3(.80,.50,.62)' : 'vec3(1.,.83,.885)'}, DEEP=${night ? 'vec3(.60,.28,.42)' : 'vec3(.96,.56,.68)'}, INK=${night ? 'vec3(.26,.11,.20)' : 'vec3(.66,.30,.42)'};
vec3 tone(vec3 p){ return mix(INK,mix(DEEP,PINK,smoothstep(.0,.55,p.z)),.35+.65*p.y); }
// Petals in the air. n: cells across, r: size in points, v: how fast. They turn over while they fall.
vec4 falling(vec2 w,float cell,float r,vec2 v,float some,float id){
  vec2 go=vec2(carried()*v.x*2.+time*V2(.96*v.x/cell,64.)*cell,time*V2(v.y/cell,64.)*cell); vec2 p=(w-go)/cell; vec2 c=floor(p), f=p-c-.5; c=mod(c,64.); float h=hash(c+id*17.), g=hash(c+id*31.+5.), k=hash(c.yx+id*7.); if(h>some) return vec4(0.);
  float t=time*W(.9+k*.9)+g*40.; vec2 at=vec2(g-.5,k-.5)*.42+vec2(.13*sin(t),.05*cos(t*2.)); vec2 d=(f-at)*cell; float s=r*(.75+.5*k); if(dot(d,d)>s*s*1.7) return vec4(0.);
  float k2=.9+k*.9; d=rot(g*6.3+.9*sin(time*W(k2*.5)+h*49.)+time*W(k2*.15))*d/s; float turn=cos(time*W(k2*1.3)+k*60.); d.x/=max(abs(turn),.24); vec3 q=petal(d,.9/s/max(abs(turn),.35)); return vec4(tone(q)*(turn>0.?1.:.90),q.x); }
// Petals lying on the water, in the perspective of its surface
vec4 afloat(vec2 w,float z,float cell,float r,float some,float id){
  vec2 p=vec2((w.x-2682.)/z,2200./z); p.y+=sin(time*W(.21)+p.x*.0012)*16.; p.x-=time*V2(7./cell,48.)*cell*(1.+id)+carried()*(30.+14.*id); vec2 q=p/cell, c=floor(q), f=q-c-.5; float cx=mod(c.x,48.), h=hash(vec2(cx,c.y)+id*13.), g=hash(vec2(c.y,cx)+id*29.), k=hash(vec2(cx+7.,c.y)+id*3.); if(h>some) return vec4(0.);
  vec2 d=(f-vec2(g-.5,k-.5)*.52)*cell+vec2(4.*sin(time*W(.7)+g*40.),5.*sin(time*W(.9)+k*40.)); float s=r*(.72+.5*g); if(dot(d,d)>s*s*4.) return vec4(0.); float sm=1.1/(s*z);
  float a=g*6.3+.35*sin(time*W(.16)+h*50.), dark=smoothstep(1.5,.6,length(d+vec2(0.,-s*.55))/s); vec3 o;
  if(k>.62){ vec2 u=rot(a)*d/s; float an=atan(u.y,u.x)+3.14159, n5=floor(an/1.256637), b=an-(n5+.5)*1.256637; float l=length(u); vec2 m=vec2(sin(b),cos(b))*l; o=petal((m-vec2(0.,.55))/vec2(.80,.52),sm*2.); if(l<.13) return vec4(mix(DEEP,vec3(.95,.72,.35),step(l,.08))*(NIGHT==1?.8:1.),1.); }
  else o=petal(rot(a)*d/s/.86,sm*1.3);
  return o.x>.01?vec4(tone(o)*(NIGHT==1?.92:1.),o.x):vec4(-dark*.28,0.,0.,0.); }
float flick(float k){ return 1.+.045*sin(time*W(6.7)+k*9.)+.035*sin(time*W(11.3)+k*23.)+.06*sin(time*W(.83)+k*5.); }
float lamps_(float x){ x=x/330.; float i=floor(x); return mix(flick(i),flick(i+1.),smoothstep(0.,1.,x-i)); }

vec3 scene(vec2 uv,vec2 s){
  vec2 p=vec2((s.x+662.5/168.)*168./961.,.5-.5*s.y), w=p*vec2(5364.,1876.); lod=max(0.,log2(max(fwidth(w.x)*(LEFT==1?1.:.72),.01))); vec2 pt=vec2(1.,-1.)/VIEW_.zw;
  float t=time, far=p.x*1.5, g=gust(.9-far*.5+.5); vec3 loose_=texture(loose,uv).rgb; vec2 ds=vec2(13.*(g-.40)+4.*sin(t*W(1.31)+w.x*.0031),5.*(g-.40)+3.*sin(t*W(1.07)+w.x*.0036+1.))+(N(w*.0022+vec2(t*V(.019),t*V(.012))).rg-.5)*vec2(16.,11.); vec3 pl=texture(play,uv).rgb; float water=texture(cut,uv).b; vec3 n0=N(w*vec2(.0011,.0014)+vec2(t*V(.020),0.)); vec3 c=vec3(0.);
  // Houses, far trees and shrubs; the plants lean with the wind and tremble
  if(water<.995){ float gl=gust(1.5-far*.4); vec2 d=loose_.b*vec2(9.*(gl-.35)+2.6*sin(t*W(2.1)+w.x*.021+w.y*.012)+3.*(n0.r-.5),1.9*sin(t*W(1.7)+w.x*.017)); c=textureLod(back,uv-d*pt,lod).rgb;
    // Light that the water throws on stone and wood
    if(pl.r>.02){ vec2 q=w*vec2(.0015,.0046); float a=N(q+vec2(t*V(.016),t*V(.011))).g, b=N(q*1.13+vec2(-t*V(.013),t*V(.017)+.37)).r, net=smoothstep(.34,.0,abs(a-b)); net*=net*smoothstep(.40,.70,N(w*.0009+vec2(t*V(.008),0.)).b); net*=mix(.55,1.55,g); c+=pl.r*net*${night ? 'vec3(.26,.17,.08)*(.04+c)' : 'vec3(.28,.26,.19)*c'}; }
#if NIGHT
    float f=lamps_(w.x); c*=1.+(f-1.)*(pl.b*1.1+pl.g*1.6);
#else
#if !LEFT
    { float sh=texture(play,uv-ds*pt).g; c*=mix(vec3(sh),vec3(1.),vec3(0.,.05,.13)); }
#endif
#endif
  }
  if(water>.005){ float z=max((w.y-1060.)/816.,.08), iz=1./z; vec2 u=vec2((w.x-2682.)*.00044*iz,iz); // A gust runs over the water in patches: R is how rough it is here, 0 in a lull
    float R=smoothstep(.20,.86,gust(1.35-far*.45)+(N(vec2((w.x-2682.)*iz*.00003-t*V(.045),iz*.16+.2)).g-.5)*1.15), push=carried()*.016;
    vec3 a=N(vec2(u.x-push-t*V(.0045),u.y*1.55-t*V(.016))), b=N(vec2(u.x*1.7-push*1.7-t*V(.007)+.3,u.y*1.9-t*V(.024))); float h=((a.r-.5)*.68+(b.r-.5)*.42)*mix(.58,1.22,R);
    if(R>.03) h+=(N(vec2(u.x*3.1-push*4.-t*V(.031),u.y*4.3-t*V(.071))).g-.5)*.62*R*smoothstep(.10,.34,z); // the small quick ripples that only wind makes
    float still_=.30+.70*smoothstep(0.,70.,w.y-1290.); vec2 off=vec2((a.g-.5)*30.,(a.r-.5)*84.)*z*still_*mix(.50,1.35,R); off.y+=h*58.*R*z*still_; float strip=b.r+(a.b-.5)*.5+h*.55*R, e=.018+.0016/z; // two pieces of the picture in turns: crisp dashes, as painted
    vec3 m=mix(textureLod(mirror,uv+(off+vec2(13.,-27.)*z*still_*mix(.45,1.2,R))*pt,0.).rgb,textureLod(mirror,uv+(off+vec2(-17.,35.)*z*still_*mix(.45,1.2,R))*pt,0.).rgb,smoothstep(.5-e,.5+e,strip));
    float lum=dot(textureLod(mirror,uv,4.).rgb,vec3(.3,.5,.2)); m*=1.+h*.34; float crest=smoothstep(.168,.168+e*1.6,h+.05*(a.b-.5))*smoothstep(.16,.50,z), deep_=smoothstep(-.150,-.150-e*1.8,h);
#if NIGHT
    float shine=smoothstep(.30,.72,m.r)*smoothstep(-.05,.25,m.r-m.b), dash=smoothstep(-.085,.03,h); m=mix(m,m*mix(.22,1.42,dash)*lamps_(w.x),shine); m=mix(m,vec3(.36,.37,.60),crest*.38*(1.-shine)); { float sp=smoothstep(.225,.26,h)*smoothstep(.60,.72,N(u*vec2(1.,6.)+vec2(0.,t*V(.05))).b); m=mix(m,vec3(.70,.74,.96),sp*.55); } m*=1.-.30*deep_*(1.-shine);
#else
    m*=1.13; m=mix(m,mix(vec3(.60,.79,.86),m*1.5,.45),crest*.34*smoothstep(.06,.34,lum)); m=mix(m,m*vec3(.60,.74,.77),deep_*.38); float sp=smoothstep(.235,.26,h)*smoothstep(.62,.72,N(u*vec2(1.,6.)+vec2(0.,t*V(.05))).b); m=mix(m,vec3(.90,.94,.90),sp*.62*smoothstep(.10,.36,lum));
#endif
    vec4 f=afloat(w,z,430.,54.,.36,0.); m=mix(m*(1.+min(f.r,0.)*step(f.a,.0)),f.rgb,f.a); f=afloat(w+vec2(70.,0.),z,270.,33.,.30,1.); m=mix(m*(1.+min(f.r,0.)*step(f.a,.0)),f.rgb,f.a);
    c=mix(c,m,water); }
  // The willow: every strand swings in its own time, its end most
  if(w.x<WIL.x+WIL.z+70.&&w.y<WIL.y+WIL.w+20.&&w.x>WIL.x-70.){ float L=loose_.g, k=pow(L,1.35), gw=gust(.55-p.x*.4); float ph=N(vec2(w.x*.00022,.37)).r*9.+N(vec2(w.x*.0007,.71)).g*2.2; vec2 d=vec2(k*(46.*(gw-.30)+13.*sin(t*W(1.18)+ph-w.y*.0062)+5.*sin(t*W(2.3)+ph*1.7-w.y*.013)),-k*7.*gw); vec2 q=in_(w-d,WIL);
    if(inside(q)){ float a=textureLod(cut,uv-d*pt,lod).g; if(a>.004) c=mix(c,textureLod(willow,q,lod).rgb*(1.+.16*(n0.g-.5)),a); } }
#if !LEFT
  { vec4 f=falling(w,300.,12.,vec2(30.,58.),.34,1.); c=mix(c,f.rgb*.94,f.a*.92); }
  // Blossoms: looser the farther they are from the trunk, and trembling in small groups
  float L=loose_.r; vec2 dh=vec2(0.);
  #define BRANCH(w_,L_) ((L_)*vec2(17.*(g-.34)+4.2*sin(t*W(1.31)+w_.x*.0031),7.5*(g-.40)+6.2*sin(t*W(1.07)+w_.x*.0036+1.)))
#if NIGHT
  for(int i=0;i<2;i++){ vec2 hook=i==0?vec2(2962.,120.):vec2(4717.,20.), o=i==0?vec2(2835.,90.):vec2(4589.,0.); vec2 mid=hook+vec2(0.,175.); float r=length(w-mid); if(r<620.){ float f=flick(float(i)*3.+1.); c+=vec3(1.,.55,.18)*exp(-r/150.)*.26*f*(1.-.6*c); vec2 h=BRANCH(hook,.30); float a=.050*(gust(.2+float(i)*.5)-.42)+.017*sin(t*W(1.9)+float(i)*2.); vec2 q=rot(a)*(w-hook-h)+hook; vec2 m=(q-o)/vec2(256.,350.);
      if(m.x>0.&&m.x<1.&&m.y>0.&&m.y<1.){ vec2 k=vec2((m.x+float(i))*.5,1.-m.y); float al=textureLod(cutlamp,k,0.).r; if(al>.004){ vec3 l=textureLod(lamp,k,0.).rgb; c=mix(c,l*(1.+(f-1.)*1.5*smoothstep(.5,.9,l.r)),al); } } } }
#endif
  if(w.y<700.){ vec3 e=N(w*.0031+vec2(t*V(.021),t*V(.013))); vec2 d=BRANCH(w,L)+(.25+L)*(e.rg-.5)*vec2(11.,13.); vec2 q=in_(w-d,vec4(2031.,0.,3333.,680.)); q.y=min(q.y,.999);
    if(inside(q)){ float a=textureLod(cut,uv-d*pt,lod).r; a*=smoothstep(0.,.01,q.y); if(a>.004){ vec3 b=textureLod(bloom,q,lod).rgb;
#if NIGHT
      float near_=exp(-length((w-vec2(2965.,310.))*vec2(1.,1.2))/330.)+.8*exp(-length(w-vec2(4720.,190.))/260.); b*=1.+near_*(flick(1.)-1.)*2.2;
#endif
      c=mix(c,b*(1.+.10*(n0.b-.5)),a); } } }
  { vec4 f=falling(w+vec2(97.,31.),420.,19.,vec2(46.,74.),.30,2.); c=mix(c,f.rgb,f.a*.96); }
  // She breathes; hair and hem follow the wind, their ends most and a little late
  vec2 q=in_(w,vec4(3640.,100.,1120.,1776.)); if(inside(q)){ vec3 m=textureLod(supple,q,0.).rgb; float b=sin(t*W(1.31)), g1=gust(.95), g2=gust(1.25); vec2 one=vec2(1.,-1.)/vec2(1120.,1776.), d=vec2(0.,-m.b*(1.7*b+.5*b*b)), h=d+m.r*vec2(17.*(g1-.30)+4.5*sin(t*W(2.05)-w.x*.018+w.y*.010),-5.*(g1-.3)+2.6*sin(t*W(1.7)-w.x*.022))
      +m.g*vec2(22.*(g2-.36)+6.5*sin(t*W(1.55)-w.x*.0105-w.y*.006),4.5*sin(t*W(1.25)-w.x*.012)-4.*(g2-.4));
    vec2 v=q-d*one; float i=floor(t/4.8), e=t-i*4.8-.4-3.4*hash(vec2(i,3.)); bool shut=e>0.&&(e<.15||(hash(vec2(i,8.))>.72&&e>.30&&e<.43)); vec2 y=w-d; float lid=shut?smoothstep(1.,.80,length((y-vec2(4169.,311.))/vec2(31.,28.))):0.;
    float ab=textureLod(cutgirl,v,lod).r; vec3 her=c; if(ab>.004){ vec3 b_=textureLod(girl,v,lod).rgb; if(lid>0.) b_=mix(b_,textureLod(girl,v+vec2(372.4/806.,-1063.4/1279.),lod).rgb,lid); her=mix(c,b_,ab); } vec2 k=q-h*one; float ac=textureLod(cutgirl,k,lod).g; if(ac>.004) her=mix(her,textureLod(cloth,k,lod).rgb,ac);
    vec2 qs=q-ds*1.15*one; float sh=textureLod(cutgirl,qs,0.).b;
#if NIGHT
    her*=1.+(flick(1.)-1.)*1.1*sh;
#else
    her*=mix(vec3(sh),vec3(1.),vec3(.03,.06,.13));
#endif
    c=mix(c,her,max(ab,ac)); }
  { float face=smoothstep(1.,1.5,length((w-vec2(4190.,300.))/vec2(210.,210.))); vec4 f=falling(w+vec2(211.,77.),640.,30.,vec2(70.,98.),.24,3.); c=mix(c,f.rgb,f.a*face); }
#endif
${night ? '' : '  c*=1.07;\n'}  return c; }`;

window.SCENE = { drift: 0, glsl: CANAL(false), left: { glsl: CANAL(false) } };
