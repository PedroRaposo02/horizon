// A pulsar: a dead star the size of a town. The wind it drives out makes rings of silver light, and a cage of threads around.
// `jets=0` in the address leaves the two jets out: the wind of src/scenes/silver.js.
window.SCENE = {
  exposure: 1.15, bloom: 1.5, stars: 0, params: { cool: '#8fb4d8', silver: '#e8edf5', warm: '#d8b48a', deep: '#101a2a', jets: +(new URLSearchParams(location.search).get('jets') ?? 1) },
  glsl: `
float line(vec4 n,float k){ vec2 a=n.rb-.5; return exp(-dot(a,a)*k); }
vec3 scene(vec2 s,vec2 px){
  vec2 q=s-vec2(.40,.06); float ti=radians(27.), ro_=radians(-24.); vec2 e=rot(ro_)*q; vec3 col=vec3(0.); float T=1.;
  // The wind: a flat ring system in the plane around the star, brighter where it comes towards us.
  const int M=46; for(int i=0;i<M;i++){ float h=(float(i)+rnd())/float(M)*2.-1.; h*=.20; vec2 g=vec2(e.x,(e.y-h*cos(ti))/sin(ti)); float r=length(g), a=atan(g.y,g.x); if(r>2.4) continue; float H=.012+.040*r;
    vec3 w=N3(vec3(g*.35,.2+h),0.).rgb-.5; float rr=r+w.x*.09*r, n=N3(vec3(a/6.2832*2.+w.y*.1,rr*.55,h*1.2),0.).g, n2=N3(vec3(a/6.2832*7.,rr*.9+w.z*.4,h*2.+.4),0.).g; float rings=pow(.5+.5*sin(log(max(rr,.03))*19.+w.y*1.6),7.)*2.1+.10;
    float inner=smoothstep(.13,.24,rr), f=inner*exp(-rr*2.5)*rings*(.05+4.2*pow(n*.45+n2*.55,5.2))+exp(-pow((rr-.24)/.022,2.))*.65*(.4+n); float dop=pow(1./(1.-.34*g.x/max(r,.05)),2.2); vec3 c=mix(silver,cool,smoothstep(.2,1.3,r)); c=mix(c,warm,smoothstep(.60,.80,N3(vec3(g*.5,.7),0.).b)*.7); col+=c*f*dop*exp(-h*h/(H*H))*.36; }
  // Two jets along the axis, crooked like smoke.
  { vec2 k=e; float y=abs(k.y), sg=sign(k.y); vec3 w=N3(vec3(k.x*.2,k.y*.42,.3),0.).rgb-.5; k.x+=w.x*.34*smoothstep(.1,1.3,y)+w.y*.10*y; float wd=.012+.050*y; float n=N3(vec3(k.x/wd*.10,k.y*.55*1.,.6),0.).g; col+=mix(silver,cool,smoothstep(0.,1.,y))*(exp(-pow(k.x/wd,2.))*(.30+1.5*pow(n,3.)))*exp(-y*1.5)*smoothstep(.02,.10,y)*(sg>0.?1.:.55)*.95*jets; }
  if(layer>3.5) return col; if(layer>.5) col=vec3(0.); // the wind moves by itself
  // The cage of threads, far around, and onto the laptop
  { vec3 ro=vec3(q*.9,-2.4); const int K=150; float dt=4.8/float(K), t=rnd()*dt; for(int i=0;i<K;i++){ vec3 p=ro+vec3(q*.02,1.)*t; t+=dt; vec3 pp=p*vec3(.70,1.02,.9); float r=length(pp), l2=N3(normalize(pp)*.5+.3,0.).r-.5; float sh=exp(-pow((r-1.12-l2*.7)/.26,2.)); if(sh<.02) continue; vec3 w=N3(p*.35+.1,0.).rgb-.5, x=p+w*.5; float f=line(N3(x*.36+.2,2.),6500.)*46.+line(N3(x*.70+.7,2.),5200.)*26.; float kn=pow(N3(p*1.9,0.).g,3.)*1.9+.15; col+=T*mix(mix(cool,silver,.55),mix(warm,silver,.4),smoothstep(.45,.62,N3(p*.4+.6,1.).b))*sh*f*kn*dt*.17; } }
  // Further out, and onto the laptop: the shell that the star threw off when it died.
  { float l=length(q*vec2(1.,1.15)), an=atan(q.y,-q.x); vec2 wv=(N3(vec3(q*.20,.3),0.).rb-.5); for(int k=0;k<3;k++){ float fk=float(k), R2=k==0?1.95:k==1?2.75:3.45, y=(l-R2-wv.x*.6)/(.22+.07*fk); if(abs(y)>1.6) continue; float x=an*R2;
      float m1=N3(vec3(x*.30+wv.y*.6,y*.16+fk*.3,.2),1.).r-.5, m2=N3(vec3(x*.52-wv.x*.5,y*.30+fk*.17,.6),1.).b-.5, m3=N3(vec3(x*.95,y*.55+fk*.21,.9),1.).r-.5; float f=exp(-m1*m1*9000.)*.9+exp(-m2*m2*5200.)*.7+exp(-m3*m3*2600.)*.32+.12*exp(-m1*m1*150.);
      float gate=smoothstep(.36,.64,N3(vec3(q*.30,.1+fk*.2),1.).r)*exp(-y*y*1.7); col+=mix(cool*.8,warm,smoothstep(-.10,.10,m2+(fk-1.)*.04)*.6)*f*gate*1.5; } }
  float glow=length(q); if(layer<.5) col+=cool*(.060*exp(-glow*2.2));
  vec3 d=normalize(vec3(turned(s,.62)*.62,1.)); float n=fbm3(d*.8+.55); if(layer>.5&&layer<1.5) return col; vec3 bg=night(d,px.y*.62,n)+deep*.35*pow(smoothstep(.38,.85,n),1.5)+vec3(.0011,.0014,.0021); return layer>1.5?bg:col+bg; }`
};
