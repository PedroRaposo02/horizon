// Shared: noise, one wind, petals in the air, lamps that flicker a little
const AIR = night => `
#define NIGHT ${night ? 1 : 0}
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
float flick(float k){ return 1.+.045*sin(time*W(6.7)+k*9.)+.035*sin(time*W(11.3)+k*23.)+.06*sin(time*W(.83)+k*5.); }
`;

// Spring Blossom Room. The branch outside, its shadow in the room, the curtain and her hair all follow one wind.
// Places are in points of the wide picture (5364 x 1876, y down).
const ROOM = night => AIR(night) + `
#if LEFT
const vec4 VIEW_=vec4(80.,769.,1921.,1108.), BLO=vec4(300.,769.,1200.,291.);
#else
const vec4 VIEW_=vec4(2031.,0.,3333.,1876.), BLO=vec4(2031.,0.,1269.,620.);
#endif
const vec4 HER=vec4(1400.,10.,2920.,1850.);
vec3 heaven(vec2 w,float t){ // sky, and clouds that drift
  float k=clamp(w.y/1050.,0.,1.); vec3 c=${night ? 'mix(vec3(.075,.050,.145),vec3(.27,.135,.30),k*k)' : 'mix(vec3(.43,.72,.88),vec3(.80,.90,.92),pow(k,1.35))'};
  vec2 a=vec2(w.x*.00026-t*V(.0011),w.y*.00125+.06), b=vec2(w.x*.00041-t*V(.0017)+.4,w.y*.0021+.5); float d=texture(clouds,a).r*.75+texture(clouds,b).g*.45; float e=smoothstep(.46,.74,d)*smoothstep(0.,.25,k)*(1.-.45*k);
${night ? `  vec2 g=w/46., i=floor(g); float h=hash(i); vec2 o=vec2(hash(i+3.),hash(i+9.))-.5; float r=length(g-i-.5-o*.7)*46.; if(h<.17) c+=vec3(.95,.90,1.)*exp(-r*r/(1.6+5.*h))*(.45+.3*sin(t*W(.5+h*5.)+h*90.))*(1.-k)*(1.-e);
  c=mix(c,vec3(.36,.20,.38),e*.55); vec2 m=(w-vec2(735.,960.))/36.; float disc=smoothstep(1.03,.97,length(m))*smoothstep(.93,1.,length(m-vec2(-.42,-.26))); c+=vec3(.50,.36,.34)*exp(-dot(m,m)*.055)*.42; c=mix(c,vec3(1.,.90,.78),disc);` : '  c=mix(c,vec3(.985,.985,.975),e*.80);'}
  return c; }
vec3 scene(vec2 uv,vec2 s){
  vec2 p=vec2((s.x+662.5/168.)*168./961.,.5-.5*s.y), w=p*vec2(5364.,1876.); lod=max(0.,log2(max(fwidth(w.x)*(LEFT==1?1.:.72),.01))); vec2 pt=vec2(1.,-1.)/VIEW_.zw; float t=time, g=gust(.55-p.x*.5);
  vec3 cu=texture(cut,uv).rgb; vec3 e=N(w*.0024+vec2(t*V(.018),t*V(.012))); vec3 c; float room=cu.g, open_=1.-room;
  // the branch: its far end swings most, the flowers tremble in small groups
  #define SWAY(x_) pow(clamp(((x_)-430.)/2700.,0.,1.),1.15)
  #define BOUGH(w_,L_) ((.10+L_)*vec2(7.*(g-.42)+2.*sin(t*W(1.2)+(w_).x*.002),15.*(g-.42)+9.*sin(t*W(.93)+(w_).x*.0016)))
  // outside: sky, then the valley with the shadows of clouds passing over it
  if(open_>.004||cu.b>0.){ vec2 d=vec2(1.6*(g-.4)+1.1*sin(t*W(1.7)+w.x*.045),.9*sin(t*W(1.3)+w.x*.06))*smoothstep(1180.,1500.,w.y)*smoothstep(1560.,1500.,w.y)*open_; c=textureLod(back,uv-d*pt,lod).rgb; float land=1.-cu.b;
    float sh=texture(clouds,vec2(w.x*.00016-t*V(.0024),w.y*.0011)).r; 
#if NIGHT
    float lit=smoothstep(.34,.62,c.r)*smoothstep(.12,.30,c.r-c.b); c*=1.+lit*open_*(.22*sin(t*W(1.3)+w.x*.021+w.y*.034)+.12*sin(t*W(2.9)+w.x*.037-w.y*.045)); c*=1.+(.10-.20*sh)*open_;
#else
    c*=mix(1.,1.14-.50*smoothstep(.38,.70,sh),open_*land*smoothstep(1520.,1440.,w.y));
#endif
    c=mix(c,heaven(w,t),cu.b); }
  else c=textureLod(back,uv,lod).rgb;
  if(open_>.004){ vec3 f0=c; vec4 f=falling(w+vec2(40.,10.),230.,9.,vec2(34.,44.),.24,1.); c=mix(c,f.rgb*.96,f.a*.9);
    vec2 d=BOUGH(w,SWAY(w.x))+(.20+SWAY(w.x))*(e.rg-.5)*vec2(13.,15.); vec2 q=in_(w-d,BLO); q.y=min(q.y,.999);
    if(inside(q)){ float a=textureLod(cut,uv-d*pt,lod).r*smoothstep(0.,.012,q.y); if(a>.004) c=mix(c,textureLod(bloom,q,lod).rgb*(1.+.10*(e.b-.5)),a); }
    f=falling(w+vec2(190.,70.),390.,17.,vec2(52.,66.),.26,2.); c=mix(c,f.rgb,f.a*.95); c=mix(f0,c,smoothstep(0.,.5,open_)); }
  // inside: the shadow of the branch wanders over floor and pillar
  vec2 ds=vec2(20.*(g-.42)+6.*sin(t*W(.93)+w.y*.0016),13.*(g-.42)+5.*sin(t*W(1.2)+w.y*.002))+(e.rg-.5)*vec2(18.,14.);
#if !LEFT
#if NIGHT
  c*=1.+room*(.05*sin(t*W(.31))+.03*sin(t*W(.77)+2.))*step(.5,texture(play,uv).g);
#else
  { float sh=texture(play,uv-ds*pt).r; c*=mix(vec3(1.),mix(vec3(sh),vec3(1.),vec3(0.,.05,.13)),room); }
#endif
#endif
  // she breathes; her hair follows the wind, the ends most and a little late
  { vec2 q=in_(w,HER); if(inside(q)){ vec3 m=textureLod(supple,q,0.).rgb; float b=sin(t*W(1.18)), g1=gust(1.0); vec2 one=vec2(1.,-1.)/HER.zw, d=vec2(-.6,-1.)*m.b*(1.6*b+.5*b*b), h=d+m.r*vec2(13.*(g1-.34)+4.*sin(t*W(1.75)-w.x*.010+w.y*.009),-3.*(g1-.3)+2.*sin(t*W(1.45)-w.y*.012));
    vec2 v=q-d*one; float i=floor(t/4.8), z=t-i*4.8-.5-3.2*hash(vec2(i,5.)); bool shut=z>0.&&(z<.16||(hash(vec2(i,9.))>.74&&z>.32&&z<.45)); vec2 y=w-d;
    vec2 ab2=textureLod(cutgirl,v,lod).rg; float ab=ab2.r; vec3 her=c; if(ab>.004){ vec3 x=textureLod(girl,v,lod).rgb;
#if !LEFT
      float lid=shut?smoothstep(1.,.80,length((y-vec2(3632.,408.))/vec2(47.,33.))):0.; if(lid>0.) x=mix(x,texture(closed,(y-vec2(3560.,350.))/vec2(140.,-120.)+vec2(0.,1.)).rgb,lid);
#endif
      her=mix(c,x,ab); }
    vec2 k=q-h*one; float ac=textureLod(cutgirl,k,lod).g; if(ac>.004) her=mix(her,textureLod(hair,k,lod).rgb,ac); float sh=textureLod(cutgirl,q-ds*.9*one,0.).b;
#if NIGHT
    her*=1.+(.05*sin(t*W(.31))+.03*sin(t*W(.77)+2.))*sh;
#else
    her*=mix(vec3(sh),vec3(1.),vec3(.02,.06,.13));
#endif
    c=mix(c,her,max(ab,ac)); } }
#if LEFT
  // the curtain fills and falls back; the folds wander down it
  { float y=clamp((w.y+60.)/1700.,0.,1.), k=y*y; float fill=gust(.25), u=w.x*.0105-y*3.; float wave=sin(u-t*W(.9)+2.*sin(y*3.-t*W(.47)))+.5*sin(u*2.1-t*W(1.5)+y*5.); float dx=k*(118.*(fill-.36)+15.*wave)+k*16.*sin(t*W(1.9)-y*8.), dy=-k*20.*(fill-.3); vec2 q=in_(w-vec2(dx*(.35+.65*smoothstep(-60.,420.,w.x)),dy),vec4(0.,760.,640.,960.)); if(inside(q)){ float a=textureLod(cutcur,q,0.).r; if(a>.004){ vec3 u_=textureLod(curtain,q,0.).rgb; u_*=1.+k*(.075*cos(u-t*W(.9)+2.*sin(y*3.-t*W(.47)))+.05*cos(u*2.1-t*W(1.5)+y*5.)); c=mix(c,u_,a); } } }
#else
  // light in the air of the room, with dust in it
  { float r=w.x*.34+w.y*.94, l=N(vec2(r*.00052+t*V(.0016),t*V(.004))).r*.6+N(vec2(r*.0016-t*V(.0026),.3)).g*.4; float ray=smoothstep(.44,.66,l)*smoothstep(5300.,2500.,w.x+w.y*.9)*smoothstep(1876.,900.,w.y*.8+200.); c+=${night ? 'vec3(.10,.08,.20)*.34' : 'vec3(1.,.84,.60)*.085'}*ray*(1.-c*.7); }
#endif
  { float face=smoothstep(1.,1.5,length((w-vec2(3680.,380.))/vec2(300.,330.))); vec4 f=falling(w+vec2(311.,177.),760.,27.,vec2(64.,84.),.17,3.); c=mix(c,f.rgb,f.a*face); }
  return c*${night ? '1.04' : '1.05'}; }`;

window.SCENE = { drift: 0, glsl: ROOM(false), left: { glsl: ROOM(false) } };
