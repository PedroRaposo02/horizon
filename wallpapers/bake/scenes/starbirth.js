// A star being born: a thick disk of copper dust with gaps swept by young planets, in a cocoon of teal gas.
window.SCENE = {
  exposure: 1.1, bloom: 1.5, stars: 0, params: { dark: '#1c0703', copper: '#c4561c', gold: '#ffb060', teal: '#19c8bd', mint: '#a8fff0' },
  glsl: `
const vec3 EYE=vec3(15.,20.,.300); // how far away, how high (degrees), how wide
float gapAt(float r){ float g=1.; g*=1.-.93*exp(-pow((r-2.05)/.13,2.)); g*=1.-.96*exp(-pow((r-3.25)/.21,2.)); g*=1.-.80*exp(-pow((r-4.55)/.16,2.)); return g; }
vec2 dust(vec3 p,float r){ // how much, how bright its threads
  float a=atan(p.z,p.x)/6.2831853, H=.030+.055*r; vec3 w=N3(vec3(a*2.,r*.17,.3),0.).rgb-.5; float sp=a+.34*log(r);
  vec4 A=N3(vec3(sp*2.,r*.34+w.x*.3,p.y*.5+.1),0.), B=N3(vec3(sp*5.,r*1.15+w.y*.4,p.y*1.3),0.), C=N3(vec3(sp*11.,r*3.1+A.r*.5,p.y*2.5),0.);
  float ring=N3(vec3(.4,r*.62,.6),0.).r-.5+.6*(N3(vec3(.7,r*1.9,.1),0.).r-.5); float y=p.y+(A.b-.5)*H*1.1, v=exp(-y*y/(H*H)); float f=B.g*.5+C.g*.5-.62;
  float d=clamp(.42+ring*1.8+(A.r-.5)*1.5+f*2.1,0.,1.5)*gapAt(r+w.z*.10); d*=smoothstep(.55,.85,r)*(1.-smoothstep(4.6,6.3,r+(A.r-.5)*1.8)); return vec2(d*v,clamp(.5+ring*1.2+f*3.2,0.,1.6)); }
vec3 scene(vec2 s0,vec2 px){
  vec2 s=rot(radians(13.))*(s0-vec2(.36,.02)); float ti=radians(EYE.y); vec3 ro=EYE.x*vec3(0.,sin(ti),-cos(ti)), f=normalize(-ro), up=cross(f,vec3(1,0,0)), rd=normalize(f+(s.x*vec3(1,0,0)+s.y*up)*EYE.z); vec3 col=vec3(0.); float T=1.;
  // The star behind and in front of the dust: its light is added where the ray passes it.
  float ts=-dot(ro,rd), near=length(ro+rd*ts); float t0=(ro.y-1.0)/-rd.y, t1=(ro.y+1.0)/-rd.y; t0=max(t0,EYE.x-7.5); t1=min(t1,EYE.x+7.5); bool lit=false; vec3 star=vec3(0.); float t=t0;
  if(rd.y<-.001) for(int i=0;i<190&&t<t1;i++){ vec3 p=ro+rd*t; float r=length(p.xz), H=.030+.055*r, ay=abs(p.y); float ds=ay>H*2.6?max((ay-H*2.4)/-rd.y*.8,.05):.028+.016*r; ds*=.7+.6*rnd();
    if(!lit&&t>ts){ lit=true; star=T*vec3(1.); }
    if(r<6.6&&ay<H*2.7){ vec2 g=dust(p,r); if(g.x>.003){ float sun=1./(.25+r*r*.34); float top=smoothstep(-.6,1.6,p.y/H); vec3 L=normalize(-p); float ph=.65+.55*max(dot(rd,-L),0.)*max(dot(rd,-L),0.);
        vec3 em=ramp4(dark,copper,gold,vec3(1.,.93,.80),clamp((.10+g.y*.62)*(.35+1.05*sun)*(.45+.75*top),0.,1.25))*(.04+2.1*sun*(.25+top)*(.25+.9*g.y))*ph; float A=1.-exp(-g.x*9.*ds); col+=T*em*A; T*=1.-A; } }
    col+=T*ds*teal*.0045*exp(-r*.30)*exp(-ay*1.6)*(1.-gapAt(r)*.5); t+=ds; if(T<.01) break; }
  if(!lit) star=vec3(T); if(layer>2.5&&layer<3.5) return vec3(1.-T,0.,0.); if(layer>.5&&layer<1.5) return col; if(layer>3.5) col=vec3(0.);
  col+=star*(vec3(1.,.90,.74)*(.012/(near*near+.004)+.30*exp(-near*1.6)));
  // Jets and the cocoon it is born in
  vec3 c=ro+rd*(-dot(ro.xz,rd.xz)/max(dot(rd.xz,rd.xz),1e-4)); float y=abs(c.y), d=length(c.xz), jw=.05+.060*y, jn=N3(vec3(c.x*.10,y*.16,sign(c.y)*.2+.3),0.).g, kn=N3(vec3(.3,y*.30,sign(c.y)*.3+.5),0.).r; vec3 J=(mix(teal,mint,.5)*exp(-d*d/(jw*jw))*(.25+2.2*pow(jn,3.))+vec3(1.)*exp(-d*d/(jw*jw*.10))*(.2+1.3*smoothstep(.45,.75,kn)))*smoothstep(.35,1.2,y)*exp(-y*.30)*1.15; col+=J*(c.y>0.?1.:mix(T,1.,smoothstep(1.2,2.6,y))); if(layer>3.5) return col;
  vec2 k=s0-vec2(.36,.02); vec3 dv=normalize(vec3(s0*.62,1.)); vec3 wq=vec3(s0*.30,.2), w=N3(wq*.7,0.).rgb-.5; wq+=w*.42; vec4 A=N3(wq,0.),B=N3(wq*2.3+.2,0.),C=N3(wq*5.7+w*.3,0.); float cl=(A.r-.5)*2.2+(B.r-.5)*1.3+(A.g*.4+B.g*.35+C.g*.25-.62)*1.8, l=length(k*vec2(.55,1.)); float den=smoothstep(-.05,.95,cl+.10+.22*smoothstep(.1,.9,l)-.55*smoothstep(.55,.0,l)), ed=pow(clamp(B.g*.5+C.g*.5,0.,1.),4.5);
  vec3 cc=ramp4(teal*.10,teal*.55,teal,mint,clamp(ed*1.5+.35*exp(-l*1.4),0.,1.))*(.10+2.3*ed)*(.16+1.2*exp(-l*1.05)); cc=mix(cc,copper*(.10+1.5*ed)*(.25+.7*exp(-l*.6)),smoothstep(.52,.72,N3(vec3(s0*.17,.8),0.).b)*.85); float back=layer<2.5?1.:0.;
  vec3 neb=cc*den*.60; vec3 dd=normalize(vec3(turned(s0,.62)*.62,1.)); vec3 bg=night(dd,px.y*.62,.4)*exp(-den*1.6)+neb+vec3(.0008,.0016,.0020); if(layer>1.5) return bg; return col+T*bg; }`
};
