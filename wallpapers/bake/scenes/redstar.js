// The edge of a dying red star that fills the horizon: boiling cells, dark spots, arches of thin bright threads.
window.SCENE = {
  exposure: 1.0, bloom: 1.6, stars: 0, params: { deep: '#3c0104', red: '#d4101a', hot: '#ff5426', white: '#ffd9b0' },
  glsl: `
const vec2 C=vec2(.10,-5.62); const float R=5.80;
vec3 heat(float t){ return ramp4(vec3(.010,.0004,.0008),deep*1.6,mix(red,hot,.25),mix(hot,white,.55),t); }
float arch(vec2 q,float a,float b,float w){ vec2 k=q/vec2(a,b); float l=length(k); vec2 g=k/vec2(a,b); return exp(-pow((l-1.)*l/max(length(g),1e-3)/w,2.)); }
vec3 scene(vec2 s,vec2 px){
  vec3 dd=normalize(vec3(turned(s,.62)*.62,1.)); if(layer>1.5) return night(dd,px.y*.62,.3)+deep*.10*smoothstep(.45,.85,fbm3(dd*.8+.15))+vec3(.0015,.0005,.0009);
  vec2 p=s-C; float l=length(p), q=l/R, an=atan(p.x,p.y), u=an*R, h=l-R; vec3 col=vec3(0.); float tt=time;
  if(q<1.){ float z=sqrt(1.-q*q); vec3 N=vec3(p/R,z); N.yz=rot(-.25)*N.yz; N.x+=tt*.0006;
    vec3 w0=N3(N*.9+vec3(0.,0.,tt*.0022),0.).rgb-.5, w1=N3(N*3.1+vec3(0.,tt*.004,0.),0.).rgb-.5; vec3 X=N+w0*.10+w1*.030;
    vec2 big=boil(X*13.+vec3(0.,0.,tt*.020)), mid=boil(X*34.+w1*1.2+vec3(tt*.035,0.,0.)); vec4 f=N3(X*9.+vec3(0.,tt*.006,0.),0.), f2=N3(X*23.+w1*.6,0.);
    float act=N3(N*1.55+.37,0.).r, spot=smoothstep(.35,.24,act), fac=smoothstep(.60,.76,act);
    float g=.34+smoothstep(.0,.22,big.y)*.17+(1.-smoothstep(0.,.9,big.x))*.12+smoothstep(0.,.22,mid.y)*.11+(1.-smoothstep(0.,.9,mid.x))*.07; g*=.62+.40*f.g+.42*(f2.r-.5)+.25*(f.r-.5); g+=pow(f2.g,7.)*.22*(.35+fac*1.4);
    float limb=pow(max(z,0.),.25); float t=g*(.62+.44*limb)*(.80+.46*act)+fac*.16-spot*.30*(.45+f.g); t+=exp(-z*13.)*.34*(.6+.7*f.g);
    col=heat(t)*(.10+2.1*t*t); }
  float w=px.y/R, edge=smoothstep(1.+w,1.-w,q); col*=edge; float O=1.-edge;
  if(h>-.03){ float H=max(h,0.);
    // Spicules: a burning lawn along the edge
    float sp=N3(vec3(u*1.5+H*.35,H*.55-tt*.004,.3),0.).g*.55+N3(vec3(u*4.2-H*.8,H*1.3-tt*.009,.6),0.).g*.45; col+=O*heat(.40+sp*.55)*exp(-H*(52.-34.*sp))*1.7;
    // Crown: long soft rays
    float ray=N3(vec3(u*.23,H*.035-tt*.0009,.1),0.).r*.55+N3(vec3(u*.75,H*.07-tt*.0018,.5),0.).r*.45; col+=O*mix(red,hot,.22)*(.23*exp(-H*3.4)+.060*exp(-H*.95))*(.25+2.6*pow(ray,2.6));
    vec3 wn=N3(vec3(u*.5,H*.5-tt*.002,.4),0.).rgb-.5; vec2 e=vec2(u,H)+wn.xy*.035*smoothstep(0.,.25,H);
    // One great eruption: a torn arch of fire, much larger than a world
    { vec2 k=e-vec2(.02,-.10); k.x+=.22*k.y; vec3 v=N3(vec3(k*.62,.15+tt*.0006),0.).rgb-.5; k+=v.xy*.22; vec2 a=k/vec2(.46,.66); float ra=length(a), th=atan(a.y,a.x); float y=(ra-1.)*2.6+v.z*1.2;
      float s1=N3(vec3(th*.36-tt*.004,y*.20+.2,.3),0.).g, s2=N3(vec3(th*.70-tt*.007,y*.46,.7),0.).g, s3=N3(vec3(th*1.5-tt*.010,y*1.0,.5),0.).g, gap=smoothstep(.30,.62,N3(vec3(th*.30-tt*.003,y*.12,.9),0.).r);
      float body=exp(-y*y*1.0), f=s1*.40+s2*.35+s3*.25, d=body*(.16+.62*smoothstep(.46,.78,f)+1.3*pow(clamp((f-.56)*2.6,0.,1.2),2.))*(.30+.9*gap)*smoothstep(-.02,.10,k.y+.06);
      float rain=pow(clamp((N3(vec3(k.x*1.5+v.x*.3,k.y*.16+tt*.004,.4),0.).g-.60)*3.2,0.,1.),2.)*smoothstep(1.02,.7,ra)*smoothstep(0.,.2,k.y); d+=rain*.30; col+=O*heat(.20+d*.62)*d*1.5; }
    // Arcades: many thin threads side by side, each a little different
    for(int a=0;a<7;a++){ float fa=float(a), u0=a==0?-1.02:a==1?-.52:a==2?.62:a==3?1.38:a==4?-2.62:a==5?-3.35:-1.95, sz=a==0?.34:a==1?.13:a==2?.17:a==3?.24:a==4?.21:a==5?.12:.085, br=a==0?1.:a==2?.8:a==3?.9:.75; vec2 k=e-vec2(u0,-.05); if(abs(k.x)>sz*2.2||k.y>sz*2.7) continue;
      float lean=(hash(vec2(fa,2.))-.5)*.5; for(int i=0;i<64;i++){ vec3 r=hash3(vec3(fa*7.+1.,float(i),4.)), r2=hash3(vec3(float(i),fa*3.+2.,9.)); float lay=pow(r.x,.8), A=sz*(.30+.75*lay), B=A*(1.10+.50*r.y), wd=.0011+.0022*r2.x*r2.x; vec2 kk=vec2(k.x-(r.z-.5)*sz*.16-lean*k.y,k.y);
        float th=atan(kk.y,kk.x), run=N3(vec3(th*.17+r.x*3.-tt*.008*(r2.z-.3),r.y*5.,r.z),1.).r; float foot=smoothstep(1.35,.1,kk.y/B); float f=arch(kk,A,B,wd)*(.15+1.7*pow(smoothstep(.28,.78,run),1.5))*(.35+.75*foot); col+=O*heat(.42+.55*run+.25*foot)*f*br*(.12+.75*r2.z*r2.z); }
      float body=exp(-pow(length(k/vec2(sz*.8,sz*1.25)),2.)*2.2); col+=O*red*body*.11*br*(.3+1.2*N3(vec3(u*1.7,H*1.7-tt*.003,.8),0.).r); } }
  if(layer<.5){ float n=fbm3(dd*.8+.15); col+=O*(night(dd,px.y*.62,.3)*exp(-dot(col,vec3(2.)))+deep*.10*smoothstep(.45,.85,n)+vec3(.0015,.0005,.0009)); }
  return col; }`
};
