// What a star left when it exploded: a shell of glowing threads, rose outside and teal within, still growing.
window.SCENE = {
  exposure: 1.2, bloom: 1.5, stars: 0, params: { rose: '#ff2f6e', coral: '#ff8a5c', teal: '#12c9c0', ice: '#bff6ff' },
  glsl: `
// Where two soft fields are both zero runs a thin line through space: real threads, and not a fog of them.
float line(vec4 n,float k){ vec2 a=n.rb-.5; return exp(-dot(a,a)*k); }
vec3 scene(vec2 s,vec2 px){
  vec2 q=s-vec2(.42,.04); float tf=.20; vec3 ro=vec3(0.,0.,-6.), rd=normalize(vec3(q*tf,1.)); float R=1.12, b=dot(ro,rd), D=b*b-36.+R*R*1.45; vec3 col=vec3(0.); float T=1., cover=0.;
  if(D>0.){ float t0=-b-sqrt(D), t1=-b+sqrt(D); const int M=110; float ds=(t1-t0)/float(M), t=t0+ds*rnd();
    for(int i=0;i<M;i++){ vec3 p=ro+rd*t; t+=ds; vec3 n=normalize(p); float lump=N3(n*.55+.1,0.).r-.5, l2=N3(n*1.5+.5,0.).r-.5; float r=length(p*vec3(.90,1.06,1.))/(1.+lump*.42+l2*.16);
      vec3 w=N3(p*.42+.2,0.).rgb-.5, x=p+w*.42+(N3(p*1.9,0.).rgb-.5)*.045;
      float shell=exp(-pow((r-.98)/.075,2.)), inn=smoothstep(1.0,.80,r)*smoothstep(.12,.55,r);
      float f1=line(N3(x*.42,2.),3600.), f2=line(N3(x*.80+.3,2.),2800.), f3=line(N3(x*1.5+.6,2.),1900.), knots=.35+1.5*pow(N3(p*2.3,0.).g,3.);
      vec3 e=mix(rose,coral,smoothstep(.40,.75,N3(p*.8,1.).r))*shell*(f1*26.+f2*17.+f3*7.)*knots+mix(teal,ice,.10)*inn*(f1*17.+f2*7.+f3*1.4)*knots; vec4 A=N3(x*.62,0.);
      e+=mix(teal,rose,smoothstep(.5,1.,r))*.030*smoothstep(1.06,.75,r)*pow(A.r+.25,3.); float sig=shell*(f1+f2+f3)*3.; col+=T*e*ds*1.7; T*=exp(-sig*ds); } cover=1.-T; }
  // The blast wave far outside: thin torn arcs, on the laptop too
  float l=length(q*vec2(1.,1.12)), an=atan(q.y,-q.x); vec2 wv=(N3(vec3(q*.20,.3),0.).rb-.5); for(int k=0;k<3;k++){ float fk=float(k), R2=k==0?1.75:k==1?2.55:3.35, y=(l-R2-wv.x*.7)/(.20+.07*fk); if(abs(y)>1.6) continue; float x=an*R2;
    float m1=N3(vec3(x*.30+wv.y*.6,y*.16+fk*.3,.2),1.).r-.5, m2=N3(vec3(x*.52-wv.x*.5,y*.30+fk*.17,.6),1.).b-.5, m3=N3(vec3(x*.95,y*.55+fk*.21,.9),1.).r-.5; float f=exp(-m1*m1*9000.)*.9+exp(-m2*m2*5200.)*.7+exp(-m3*m3*2600.)*.32; f+=.10*exp(-m1*m1*160.);
    float gate=smoothstep(.40,.66,N3(vec3(q*.30,.6+fk*.2),1.).r)*exp(-y*y*1.7); col+=T*mix(mix(rose,coral,.2),teal,smoothstep(-.12,.12,m2+(fk-1.)*.05))*f*gate*.55; }
  vec3 d=normalize(vec3(turned(s,.62)*.62,1.)); float n=fbm3(d*.75+.3), n2=fbm3(d*1.7+.7); vec3 haze=(mix(rose,teal,smoothstep(.35,.65,fbm3(d*.5+.8)))*.050*pow(smoothstep(.40,.85,n*.6+n2*.5),1.5)+vec3(.0012,.0014,.0024));
  if(layer>.5&&layer<1.5) return col; if(layer>1.5) return night(d,px.y*.62,n)+haze; if(layer<.5) col+=T*(night(d,px.y*.62,n)+haze); return col; }`
};
