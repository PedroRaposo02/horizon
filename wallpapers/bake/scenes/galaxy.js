// A great blue spiral galaxy, painted as it is seen: a thick, uneven disk with a round heart, dark dust in relief and
// millions of stars. Half a turn is eight pictures; the galaxy looks the same after half a turn, so that is all of it.
window.SCENE = {
  exposure: 1.62, bloom: 1.3, stars: 0, memory: 0.8, params: { arm: '#1668ff', young: '#c8e6ff', core: '#ffcf94', rose: '#ff4f86' },
  glsl: `
const vec3 LENS=vec3(16.,30.,.285); // how far away, how high (degrees), how wide. The player uses the same.
const float TURN=.0139626; // radians in a second: an eighth of half a turn in 28.125 s
// Everything is made of noise in a plane where all angles are doubled: that repeats after half a turn.
vec2 twice(vec2 q){ return vec2(q.x*q.x-q.y*q.y,2.*q.x*q.y)/max(length(q),.02); }
struct Gas { float light, dust, birth, haze; };
Gas gas(vec3 p,float r,vec2 q){ // q: the place in the plane, turned along with the galaxy
  Gas g; vec2 k=twice(q); float w=log(max(r,.06))*2.35, ph=atan(q.y,q.x); vec2 un=twice(rot(-w*.95)*q);
  vec4 A=N3(vec3(un*.21,.3+p.y*.5),0.), B=N3(vec3(k*.33+(A.rb-.5)*.24,p.y*1.1+.6),0.), C=N3(vec3(k*.78+(B.rb-.5)*.26,p.y*.9+.1),0.), D=N3(vec3(k*1.75+(C.rb-.5)*.18,p.y*1.6+.4),0.);
  // And threads that follow the arms: the phase within an arm goes round a ring in the noise, the way along it is short.
  float u=2.*(ph-w)+(A.r-.5)*2.3+(B.r-.5)*1.3+(C.r-.5)*.55, lr=log(max(r,.06)); vec2 c1=vec2(cos(u),sin(u)); vec4 L1=N3(vec3(c1*.17+(B.rb-.5)*.05,lr*.30+p.y*.2),0.), L2=N3(vec3(c1*.42+(C.rb-.5)*.10,lr*.62+.4+p.y*.35),0.), L3=N3(vec3(c1*.95+(D.rb-.5)*.09,lr*1.35+.7+p.y*.7),0.);
  float s1=.5+.5*c1.x, s2=.5+.5*cos(2.*u+1.2), armv=pow(s1,2.4)+.40*pow(s2,3.)*smoothstep(1.0,2.6,r), fil=L1.g*.16+L2.g*.24+L3.g*.22+C.g*.20+D.g*.18;
  float edge=pow(.5+.5*cos(u+.95),4.)+.45*pow(.5+.5*cos(2.*u+2.3),4.)*smoothstep(1.,2.6,r), vein=L1.g*.18+L2.g*.32+L3.g*.24+C.g*.26;
  float lum=clamp((fil-.52)*3.6,0.,1.4); g.light=armv*(.065+4.6*pow(lum,2.25))+.006+.10*pow(lum,3.); g.haze=(.22+.8*armv)*(.35+B.r); g.dust=edge*smoothstep(.54,.68,vein)*4.6+smoothstep(.63,.74,vein)*(.6+1.7*armv)+smoothstep(.66,.80,C.g*.5+D.g*.5)*(.6+1.6*armv)+edge*.18; g.dust*=smoothstep(.14,.55,r);
  g.birth=smoothstep(.62,.70,C.b*.55+D.r*.45)*armv*smoothstep(.54,.66,fil)*2.2; return g; }
vec3 scene(vec2 s,vec2 px){
  if(layer>1.5) { vec3 d=normalize(vec3(turned(s,.62)*.62,1.)); float w=px.y*.62; vec3 c=vec3(.0010,.0016,.0036)+(starsAt(d,26.,.35,w)+starsAt(d.yxz,58.,.34,w)*.6+starsAt(d,120.,.4,w)*.4)*.75;
    s-=vec2(.20,.05); s=rot(radians(-22.))*s; vec2 far=rot(.7)*(s-vec2(-1.02,-.44)); float fd=length(far*vec2(1.,2.6)); c+=mix(arm,core,exp(-fd*30.))*(.55*exp(-fd*26.)+.9*exp(-fd*fd*9000.)); vec2 f2=rot(-.4)*(s-vec2(.98,.62)); return c+core*.35*exp(-length(f2*vec2(3.4,1.))*52.); }
  s-=vec2(.20,.03); s=rot(radians(-20.))*s; float ti=radians(LENS.y); vec3 ro=LENS.x*vec3(0.,sin(ti),-cos(ti)), f=normalize(-ro), up=cross(f,vec3(1,0,0)), rd=normalize(f+(s.x*vec3(1,0,0)+s.y*up)*LENS.z);
  vec3 col=vec3(0.); float T=1.; mat2 M=rot(time*TURN); const float TOP=.85; float t=(TOP-ro.y)/rd.y, t1=(-TOP-ro.y)/rd.y; if(rd.y>-.01) return vec3(0.);
  for(int i=0;i<170&&t<t1;i++){ vec3 p=ro+rd*t; float r=length(p.xz), ay=abs(p.y), h=.040+.021*r, near=max(ay-h*3.4,0.); float ds=near>0.?max(near/-rd.y*.75,.045):.034; ds*=.7+.6*rnd(); p+=rd*ds*rnd(); r=length(p.xz); t+=ds; if(r>6.3) continue;
    vec2 q=M*p.xz; float R3=length(p*vec3(1.,1.45,1.)), fall=exp(-r*.46)*smoothstep(6.0,3.0,r);
    vec3 e=core*(2.5*exp(-R3*2.9)+7.*exp(-R3*R3*26.))+mix(core,vec3(1.,.72,.52),.4)*.055*exp(-r*.9)*exp(-ay*ay/(h*h*9.)); float sig=0.;
    if(ay<h*3.6){ Gas g=gas(p,r,q); vec2 k=twice(q); float bump=(N3(vec3(k*.45,.8),0.).r-.5)*h*2.6, y=p.y-bump, thin=exp(-y*y/(h*h*.8)), veil=exp(-p.y*p.y/(h*h*4.));
      e+=mix(arm,young,smoothstep(.10,2.3,g.light))*g.light*thin*fall*15.*smoothstep(.10,.9,r)+rose*g.birth*thin*fall*5.5*smoothstep(.6,1.4,r)+mix(core,arm,smoothstep(.3,2.2,r))*g.haze*veil*fall*.26;
      sig=g.dust*exp(-y*y/(h*h*.42))*exp(-r*.34)*30.;
      // Single stars, large and small, all through the thickness of the disk.
      for(int j=0;j<2;j++){ float n=j==0?13.:27.; vec3 c=vec3(q*n,p.y*n), id=floor(c); vec3 o=hash3(id+n); if(o.z<(.030+.10*min(g.light,1.6))*smoothstep(6.,2.6,r)){ vec3 c0=(id+.5+(o-.5)*.6*vec3(1.,1.,0.))/n; vec3 sp=vec3(transpose(M)*c0.xy,c0.z).xzy; vec3 dv=sp-ro; float b=length(dv-rd*dot(dv,rd)), w=.0062; float m=pow(fract(o.z*733.1),5.); e+=mix(young,vec3(1.,.85,.7),step(.8,fract(o.x*91.)))*exp(-b*b/(w*w))*m*(j==0?70.:44.)*exp(-r*.32); } } }
    float A=exp(-sig*ds); col+=T*e*ds*mix(1.,A,.5); T*=mix(vec3(A).x,pow(A,.8),0.); }
  return col; }`
};
