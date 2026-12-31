// A great blue spiral galaxy, turning as one. Warm old stars in the middle, young blue ones and pink clouds in the arms.
window.SCENE = {
  exposure: 1.45, bloom: 1.5, stars: 0, memory: 0.8, params: { arm: '#2f6bff', young: '#8fc0ff', core: '#ffd9a0', rose: '#ff5c8a' },
  glsl: `
vec4 disc(vec3 p,float r,float lod){ // light of the arms, old stars, dust, birth clouds
  float ph=atan(p.z,p.x), a=ph-time*.006, w=log(max(r,.05))*3.05;
  float ca=cos(a),sa=sin(a); vec2 q=mat2(ca,-sa,sa,ca)*vec2(r,0.);
  vec2 k=rot(-w*.82)*q; vec3 n=vec3(k*.55,p.y*1.4+.3), m=vec3(q*.9,p.y*2.+.6);
  vec4 A=N3(n,lod), B=N3(m*1.7,lod), D=N3(vec3(q*2.9+(B.rb-.5)*.35,p.y*3.),lod);
  float tw=(A.r-.5)*1.5+(B.r-.5)*.8;
  float s1=cos(2.*(a-w)+tw*2.1), s2=cos(4.*(a-w)+1.3+tw*2.7);
  float armv=pow(clamp(.5+.5*s1,0.,1.),2.2)+.45*pow(clamp(.5+.5*s2,0.,1.),3.)*smoothstep(1.,2.6,r);
  float fil=A.g*.4+B.g*.4+D.g*.2, light=armv*(.03+5.2*pow(fil,5.2))+.02*B.r;
  float s3=cos(2.*(a-w)+tw*2.4+.95), dust=pow(clamp(.5+.5*s3,0.,1.),3.)*smoothstep(.38,.70,A.g*.40+B.g*.60)*2.2+smoothstep(.56,.80,B.g)*1.3+smoothstep(.55,.85,D.g)*.6;
  float birth=smoothstep(.64,.74,D.r*.6+B.b*.4)*armv;
  return vec4(light,B.a*.5+.5,dust*smoothstep(.25,.8,r),birth); }
vec3 flat_(vec2 s){ // seen along the same slanted ray everywhere, but spread out as if from above
  float ti=radians(24.); vec3 rd=normalize(vec3(0.,-sin(ti),cos(ti))); vec3 q=vec3(s.x,0.,s.y)*5.5, col=vec3(0.); float T=1.; const float H=.24; const int N=30; float len=2.*H/-rd.y, ds=len/float(N), z=-len*.5+ds*rnd();
  for(int i=0;i<N;i++){ vec3 p=q+rd*z; float r=length(p.xz); z+=ds; if(r>5.4) continue; float fall=exp(-r*.66)*smoothstep(5.2,2.6,r), h=.035+.020*r; vec4 g=disc(p,r,0.);
    float thin=exp(-p.y*p.y/(h*h)), old=exp(-p.y*p.y/(h*h*5.)); vec3 e=mix(arm,young,smoothstep(.45,1.5,g.x))*g.x*thin*fall*15.+rose*g.w*thin*fall*11.*smoothstep(.7,1.5,r);
    e+=core*old*exp(-r*2.1)*2.6+mix(core,arm*.6,smoothstep(.2,1.9,r))*old*fall*.10; col+=T*e*ds*1.15; T*=exp(-g.z*exp(-p.y*p.y/(h*h*.35))*fall*46.*ds); }
  float r=length(q.xz); if(r<5.2&&r>.5){ vec4 g=disc(q,r,0.); for(int k=0;k<3;k++){ float n=k==0?19.:k==1?37.:61.; vec2 c=q.xz*n, id=floor(c); vec3 h=hash3(vec3(id,n)); float w=max(.07,n*5.5/res.y*1.5), dd=length(fract(c)-.5-(h.xy-.5)*.7);
    col+=young*step(h.z,.10+.42*g.x)*pow(fract(h.z*73.),5.)*exp(-dd*dd/(w*w))*1.7*exp(-r*.32); } }
  return col; }
vec3 scene(vec2 s,vec2 px){
  if(layer>.5&&layer<1.5) return flat_(s);
  if(layer>1.5) { vec3 d=normalize(vec3(turned(s,.62)*.62,1.)); float w=px.y*.62; vec3 c=vec3(.0010,.0016,.0036)+(starsAt(d,26.,.35,w)+starsAt(d.yxz,58.,.34,w)*.6+starsAt(d,120.,.4,w)*.4)*.75;
    s-=vec2(.20,.05); s=rot(radians(-22.))*s; vec2 far=rot(.7)*(s-vec2(-1.02,-.44)); float fd=length(far*vec2(1.,2.6)); c+=mix(arm,core,exp(-fd*30.))*(.55*exp(-fd*26.)+.9*exp(-fd*fd*9000.)); vec2 f2=rot(-.4)*(s-vec2(.98,.62)); return c+core*.35*exp(-length(f2*vec2(3.4,1.))*52.); }
  s-=vec2(.20,.05); s=rot(radians(-22.))*s; float ti=radians(24.);
  vec3 ro=6.7*vec3(0.,sin(ti),-cos(ti)), f=normalize(-ro), rt=vec3(1,0,0), up=cross(f,rt), rd=normalize(f+(s.x*rt+s.y*up)*.52);
  vec3 col=vec3(0.); float T=1.; const float H=.24; float t0=(H-ro.y)/rd.y, t1=(-H-ro.y)/rd.y;
  if(rd.y<-.001){ const int N=26; float ds=(t1-t0)/float(N), z=t0+ds*rnd();
    for(int i=0;i<N;i++){ vec3 p=ro+rd*z; float r=length(p.xz); z+=ds; if(r>5.4) continue;
      float fall=exp(-r*.66)*smoothstep(5.2,2.6,r), h=.035+.020*r; vec4 g=disc(p,r,0.);
      float thin=exp(-p.y*p.y/(h*h)), old=exp(-p.y*p.y/(h*h*5.));
      vec3 e=mix(arm,young,smoothstep(.45,1.5,g.x))*g.x*thin*fall*15.+rose*g.w*thin*fall*11.*smoothstep(.7,1.5,r);
      e+=core*old*exp(-r*2.1)*2.6+mix(core,arm*.6,smoothstep(.2,1.9,r))*old*fall*.10;
      float sig=g.z*exp(-p.y*p.y/(h*h*.35))*fall*46.; col+=T*e*ds*1.15; T*=exp(-sig*ds); } }
  { float b=dot(ro,rd); vec3 c=ro-rd*b; c.y*=1.45; float d=length(c); col+=core*(.85*exp(-d*3.4)+1.9*exp(-d*d*42.)+.05*exp(-d*.9))*mix(.45,1.,T); col+=vec3(1.,.93,.82)*exp(-d*d*420.)*2.6; }
  // The galaxy's own brightest stars, fixed to it.
  float tp=-ro.y/rd.y; if(tp>0.){ vec3 p=ro+rd*tp; float r=length(p.xz); if(r<5.2&&r>.5){ vec2 q=rot(time*.006)*p.xz; vec4 g=disc(p,r,0.);
    for(int k=0;k<2;k++){ float n=k==0?17.:31.; vec2 c=q*n, id=floor(c); vec3 h=hash3(vec3(id,n)); float foot=length(px)*.5*n*4.7, w=max(foot,.05);
      float dd=length((fract(c)-.5-(h.xy-.5)*.7)*vec2(1.,1.)); col+=young*step(h.z,.10+.42*g.x)*pow(fract(h.z*73.),5.)*exp(-dd*dd/(w*w))*1.5*exp(-r*.32); } } }
  vec3 bg=vec3(.0010,.0016,.0036); vec2 far=s-vec2(-1.02,-.44); far=rot(.7)*far; float fd=length(far*vec2(1.,2.6)); bg+=mix(arm,core,exp(-fd*30.))*(.55*exp(-fd*26.)+.9*exp(-fd*fd*9000.));
  vec2 f2=rot(-.4)*(s-vec2(.98,.62)); float g2=length(f2*vec2(3.4,1.)); bg+=core*.35*exp(-g2*52.);
  return col+bg*T; }`
};
