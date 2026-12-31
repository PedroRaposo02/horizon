// What joins the two displays. 10-13: the small things on the laptop. 20-23: strips of gas, dust, stars and light that
// repeat from left to right; the player lays them along a curve and lets them stream.
window.SCENE = {
  exposure: 1.0, bloom: 1.1, stars: 0, params: { none: 0 },
  glsl: `
vec3 ball(vec2 p){ return vec3(p,sqrt(max(1.-dot(p,p),0.))); }
float crater(vec3 n,float f,float seed){ // height of the ground: bowls with a rim
  vec3 x=n*f,i=floor(x); float h=0.; for(int a=-1;a<=1;a++)for(int b=-1;b<=1;b++)for(int c=-1;c<=1;c++){ vec3 g=i+vec3(a,b,c), r=hash3(g+seed); if(r.z>.62) continue; vec3 o=g+.5+(hash3(g*1.7+seed+3.)-.5)*.8; float R=.18+.30*r.x*r.x, d=length(x-o)/R; h+=R*((d<1.?(d*d-1.)*.55:0.)+.34*exp(-pow((d-1.02)*4.,2.))); } return h; }
float ground(vec3 n){ return crater(n,2.3,1.)*.42+crater(n,5.,9.)*.20+crater(n,11.,17.)*.09+(fbm3(n*.6)-.5)*.05+(N3(n*2.3,0.).a-.5)*.012; }
vec3 bump(vec3 n,float k){ float e=.006,h=ground(n); vec3 a=normalize(cross(n,vec3(.2,1.,.1))),b=cross(n,a); return normalize(n-k*(a*(ground(normalize(n+a*e))-h)+b*(ground(normalize(n+b*e))-h))/e); }
vec3 fire(float t){ vec3 c=mix(vec3(.10,.008,.001),vec3(.75,.085,.006),smoothstep(0.,.26,t)); c=mix(c,vec3(1.,.20,.016),smoothstep(.18,.50,t)); c=mix(c,vec3(1.,.40,.075),smoothstep(.46,.88,t)); return mix(c,vec3(1.,.70,.36),smoothstep(.88,1.7,t)); }
vec3 scene(vec2 s,vec2 px){
  float R=.55,l=length(s)/R,w=2./res.y/R,in_=smoothstep(1.+w,1.-w,l); vec3 col=vec3(0.); vec2 L2=normalize(vec2(.95,.30));
  if(layer<10.5){ // a frozen world, a thin crescent of amber light on ice
    vec3 N=ball(s/R/max(l,1.)),n=N; n.xz=rot(.6)*n.xz; vec3 L=normalize(vec3(L2*.80,-.60)); float a=fbm3(n*.55+.2),cr=N3(n*.9+a*.3,0.).g,c2=N3(n*2.4+a*.4,0.).g; float ice=.45+.55*smoothstep(.35,.65,a)-.30*smoothstep(.74,.90,cr)-.16*smoothstep(.76,.92,c2);
    vec3 m=normalize(N+(vec3(N3(n*2.1,0.).r,N3(n*2.1+.3,0.).r,.5)-.5)*.16); float lit=pow(max(dot(m,L),0.),.8);
    col=(vec3(1.,.66,.36)*vec3(.86,.93,1.)*lit*ice*4.2+vec3(.006,.010,.018)*ice*(.5+.5*N.z))*in_;
    float rim=pow(max(dot(normalize(s+1e-5),L2),0.),2.5); col+=vec3(.55,.68,1.)*rim*(pow(min(l,1.),26.)*in_*.35+exp(-max(l-1.,0.)*26.)*(1.-in_)*.22); return col; }
  if(layer<11.5){ // young stars in a faint shell
    float an=atan(s.y,s.x),d=length(s*vec2(1.,1.12)),n=fbm3(vec3(s*.55,.3)),n2=N3(vec3(s*1.3+n*.3,.7),0.).g; float sh=exp(-pow((d-.50-.16*(n-.5))*9.,2.)),fil=.25+1.6*pow(n2,3.);
    col=mix(vec3(.20,.10,.95),vec3(.95,.20,.75),smoothstep(-.3,.6,s.x*.8+s.y*.3+(n-.5)))*(sh*fil*(.55+.45*dot(normalize(s+1e-4),L2))*.30+.050*exp(-d*d*5.)*n2);
    for(int i=0;i<46;i++){ vec3 h=hash3(vec3(float(i)*1.7,3.1,8.4)),g=hash3(vec3(float(i)*2.3,7.7,1.9)); float r=.40*pow(h.x,.85)*(.45+.55*h.y),q=h.z*6.2831; vec2 c=s-vec2(cos(q),sin(q))*r; float m=pow(g.x,4.),e=length(c),k=.0052+.0075*m; vec3 t=mix(vec3(.62,.74,1.),vec3(1.,.90,.94),g.y); col+=t*((.7+6.*m)*exp(-e*e/(k*k))+.13*m*exp(-e*22.)+.012*exp(-e*9.)*m); }
    return col*(1.-smoothstep(.80,.98,length(s))); }
  if(layer<12.5){ // a small companion galaxy, a little torn by the big one
    vec2 p=rot(.5)*s; p.y*=2.5; p.y+=.22*p.x*p.x*sign(p.x); float r=length(p),a=atan(p.y,p.x),sp=.5+.5*cos(2.*(a-3.0*log(max(r,.03)))+(fbm3(vec3(p*.7,.2))-.5)*3.); float n=N3(vec3(p*1.4,.4),0.).g*.5+N3(vec3(p*3.7,.7),0.).g*.5;
    float e=exp(-r*4.6)*smoothstep(.95,.35,r); col=mix(vec3(.10,.22,.95),vec3(.35,.60,1.),n)*pow(sp,1.6)*pow(n,3.2)*e*5.2+vec3(.10,.17,.5)*e*.25+vec3(1.,.78,.50)*(exp(-r*13.)*1.3+exp(-r*r*900.)*2.);
    vec2 g=p*26.; vec3 h=hash3(vec3(floor(g),4.)); col+=vec3(.6,.78,1.)*step(h.z,.35*sp+.05)*pow(h.x,6.)*exp(-pow(length(fract(g)-.5)*5.,2.))*e*7.; return col*(1.-smoothstep(.80,.98,length(s))); }
  if(layer<13.5){ // a cratered moon in the light of the aurora
    vec3 N=ball(s/R/max(l,1.)),n=N; n.xy=rot(.5)*n.xy; vec3 b=bump(n,1.15); b.xy=rot(-.5)*b.xy; vec3 L=normalize(vec3(.88,-.05,-.12)); float al=.5+.5*smoothstep(.35,.66,fbm3(n*.5+.4)); float lit=max(dot(b,L),0.),lo=max(dot(b,normalize(vec3(.25,-.95,.15))),0.);
    col=(vec3(.17,.74,.47)*lit*1.05+vec3(.05,.42,.34)*lo*.16+vec3(.22,.13,.62)*max(dot(b,normalize(vec3(.2,.9,.3))),0.)*.10+vec3(.006,.010,.012))*al*in_; return col; }
  float u=(s.x/aspect)*.5+.5, v=s.y, p2=v*v;
  if(layer<20.5){ float w1=N3(vec3(u*2.,v*.10,.2),0.).r-.5,w2=N3(vec3(u*3.,v*.2,.6),0.).b-.5; float y=v+w1*.75+w2*.35; float a=N3(vec3(u*2.+w2*.1,y*.42,.35),0.).g,b=N3(vec3(u*4.+w1*.2,y*1.05,.8),0.).g,c=N3(vec3(u*9.,y*2.3,.5),0.).r;
    float body=exp(-y*y*9.),th=pow(clamp((a*.5+b*.5-.40)*1.9,0.,1.),2.4); float d=body*(.10+1.5*th)+.55*th*exp(-y*y*3.2); d*=.55+.9*c; return fire(.18+d*1.05)*d*1.7*(1.-smoothstep(.75,1.,abs(v))); }
  if(layer<21.5){ float w1=N3(vec3(u*1.,v*.12,.1),0.).r-.5; float y=v+w1*.9,a=N3(vec3(u*2.,y*.36+w1*.2,.3),0.).r,b=N3(vec3(u*3.+w1*.3,y*.7,.6),0.).g,c=N3(vec3(u*8.,y*1.9+a*.4,.2),0.).g; float d=exp(-y*y*3.6)*pow(clamp(a*.55+b*.45-.18,0.,1.),1.7)*(.35+1.5*pow(c,2.6));
    vec3 k=mix(vec3(.10,.09,.85),vec3(.50,.10,.95),smoothstep(.25,.75,a)); k=mix(k,vec3(1.,.22,.55),smoothstep(.72,.95,b)*.7); return k*d*1.55*(1.-smoothstep(.70,1.,abs(v))); }
  if(layer<22.5){ float w1=N3(vec3(u*1.,v*.1,.4),0.).r-.5; float y=v+w1*.55,dn=exp(-y*y*5.5),a=N3(vec3(u*3.,y*.6,.2),0.).g; col=vec3(.05,.13,.55)*dn*pow(a,2.5)*.40;
    for(int k=0;k<3;k++){ float n=k==0?40.:k==1?72.:120.; vec2 g=vec2(u*n,v*n/aspect); vec3 h=hash3(vec3(mod(floor(g.x),n),floor(g.y),n)); vec2 f=fract(g)-.5-(h.xy-.5)*.7; float w0=n/res.x*1.7,m=pow(fract(h.z*57.),7.); col+=mix(vec3(.55,.74,1.),vec3(1.,.86,.70),step(.8,h.x))*step(h.z,.05+.75*dn*(.4+a))*(.12+2.8*m)*exp(-dot(f,f)/(w0*w0)); } return col*(1.-smoothstep(.75,1.,abs(v))); }
  { float w1=N3(vec3(u*1.,.2,.4),0.).r-.5,w2=N3(vec3(u*3.,.5,.1),0.).b-.5; float y=v+.45+w1*.5+w2*.16; float ray=pow(smoothstep(.25,.82,N3(vec3(u*9.,.3,y*.03),0.).r*.6+N3(vec3(u*21.,.7,y*.03),0.).b*.4),1.4),up=y>0.?smoothstep(0.,.05,y)*(exp(-y*4.2)+.18*exp(-y*1.9)):0.; float str=.35+.65*smoothstep(.3,.7,N3(vec3(u*2.,.8,.6),0.).r);
    vec3 k=mix(vec3(.012,1.,.27),vec3(.01,.67,.45),smoothstep(.05,.35,y)); k=mix(k,vec3(.19,.045,1.),smoothstep(.30,.95,y)); return k*up*str*(.16+1.3*ray)*.85*(1.-smoothstep(.75,1.,abs(v))); }
}`
};
