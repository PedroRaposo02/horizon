// Green aurora over the night side of a planet, seen from orbit.
window.SCENE = {
  exposure: 1.0, bloom: 1.5, stars: 0, memory: 0.8, params: { low: '#1dff8f', mid: '#18d6b0', high: '#7a3cff', air: '#3fa9ff' },
  glsl: `
const float R=20.;
float curtain(vec2 g,float t){ // bright where a folded sheet stands
  vec2 w=N3(vec3(g*.045,t*.0035),0.).rb-.5; vec2 q=g+w*9.;
  float a=N3(vec3(q*.034,t*.0045+.3),0.).r-.5, b=N3(vec3(q*.11+3.,t*.007+.7),0.).r-.5;
  float s1=exp(-pow(a*24.,2.)), s2=exp(-pow(b*24.,2.))*.35; return s1+s2*smoothstep(.0,.2,abs(a)); }
vec3 scene(vec2 s,vec2 px){
  vec3 ro=vec3(0.,R+2.5,0.), f=normalize(vec3(0.,-.25,1.)), rt=vec3(1,0,0), up=cross(f,rt); vec2 u=rot(-.13)*s; vec3 rd=normalize(f+(u.x*rt+u.y*up)*.66);
  float b=dot(ro,rd), c=dot(ro,ro), D=b*b-c+R*R, near=sqrt(max(c-b*b,0.)); bool ground=D>0.&&b<0.; float tg=ground?-b-sqrt(D):1e4;
  float dr=.066; vec3 col=vec3(0.), P=ro+rd*tg;
  if(ground){ vec3 N=P/R; vec2 g=P.xz+vec2(0.,dr*R); vec4 a=N3(vec3(g*.030,.1),0.), k=N3(vec3(g*.11+a.rb*.5,.5+time*.0003),0.), e=N3(vec3(g*.42+k.rb*.4,.2),0.);
    float cl=smoothstep(.44,.78,a.r*.42+k.r*.36+e.r*.22), fr=pow(1.-max(dot(-rd,N),0.),3.), relief=.55+(k.r-N3(vec3(g*.11+a.rb*.5+vec2(.02,.03),.5+time*.0003),0.).r)*6.+(e.g-.5)*.9;
    float glow=0.; for(int i=0;i<3;i++) glow+=curtain(g+vec2(float(i)*1.6-1.6,float(i-1)),time)*.33;
    vec3 sea=vec3(.0016,.0045,.0085)+air*.004*fr; vec3 moonl=vec3(.10,.14,.20)*.55;
    col=sea+cl*(moonl*clamp(relief,.08,1.6)+low*glow*.13*clamp(relief,.3,1.4))+low*glow*.018; col+=air*fr*.05; }
  else { vec2 u2=rot(-.13)*turned(s,.66); vec3 d=normalize(f+(u2.x*rt+u2.y*up)*.66); d.yz=rot(-.03)*d.yz; float m=exp(-pow(dot(d,normalize(vec3(.75,-.45,.35)))*2.6+(fbm3(d*.5)-.5)*.5,2.)*2.), cl=smoothstep(.42,.8,fbm3(d*.9+.3))*m, ln=smoothstep(.52,.78,N3(d*1.2+.4,0.).g)*m; float w=px.y*.66;
    col=vec3(.0012,.002,.0045)+(vec3(.030,.040,.072)*cl+vec3(.035,.018,.022)*cl*cl)*(1.-.8*ln);
    col+=starsAt(d,22.,.16,w)+starsAt(d.zxy,52.,.25,w)*.6+starsAt(d.yzx,120.,.34,w)*(.25+cl)+starsAt(d,240.,.45,w)*(.1+cl); }
  // The thin shell of air along the edge, with its faint green line.
  float h=near-R; if(!ground||h>-.6){ float hh=max(h,0.); float a=exp(-hh*7.5)*(ground?exp(-max(tg-9.,0.)*0.)*smoothstep(-.6,0.,h):1.); col+=air*a*.16+vec3(.5,.75,1.)*exp(-hh*26.)*a*.12+low*.045*exp(-pow((h-.42)*16.,2.)); }
  // Curtains between two shells.
  float lo=R+.32, hi=R+3.4; float Dh=b*b-c+hi*hi;
  if(Dh>0.){ float t0=max(-b-sqrt(Dh),0.), t1=min(-b+sqrt(Dh),tg); const int N=84; float len=min(t1-t0,34.), ds=len/float(N), z=t0+ds*rnd(); vec3 A=vec3(0.);
    for(int i=0;i<N;i++){ vec3 p=ro+rd*z; z+=ds; float r=length(p), y=(r-lo)/(hi-lo); if(y<0.) continue; vec2 g=p.xz*(R/r)+vec2(0.,dr*R);
      float cs=curtain(g,time); if(cs<.015) continue; float ray=N3(vec3(g*.42,time*.010),0.).r*.6+N3(vec3(g*1.1,time*.016),0.).b*.4; ray=pow(smoothstep(.25,.80,ray),1.4);
      float top=.35+.65*N3(vec3(g*.06+7.,time*.003),0.).b, v=smoothstep(0.,.045,y)*(exp(-y*6.2/top)+.20*exp(-y*2.4)); 
      vec3 k=mix(low,mid,smoothstep(.04,.24,y)); k=mix(k,high,smoothstep(.16,.60,y)); A+=k*cs*v*(.10+2.3*ray)*ds; }
    col+=A*1.25*exp(-max(t0-6.,0.)*.02); }
  return col; }`
};
