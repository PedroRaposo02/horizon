// The globe and its rings are worked out here: a ball with a map of clouds around it, and a flat disk whose make-up is one
// thin picture from the inside out. They shade each other. The outer rings are wide enough to reach across the laptop.
const PLANET = `
const vec2 C=vec2(.54,.03); const float R=.66, E=6.2, IN=1.18, OUT=6.6; const mat2 M=mat2(.991445,-.130526,.130526,.991445); // turned by 7.5 degrees
const float SI=.250380, CO=.968148; const vec3 RO=E*vec3(0.,SI,-CO), F=vec3(0.,-SI,CO), UP=vec3(0.,CO,SI), L=vec3(-.640,.437,-.632); // seen from 14.5 degrees above the rings
vec4 rings_(float r,float w){ float u=(r-IN)/(OUT-IN); return u<0.||u>1.?vec4(0.):textureLod(rings,vec2(u,.5),max(log2(w*755.7),0.)).rgbb; } // how thick, how bright, how blue
#if !LEFT
vec3 ball(vec3 N){ float lo=atan(N.z,N.x)*.1591549+.5, la=asin(clamp(N.y,-1.,1.))*.3183099+.5, x=fract(time/36.), y=fract(x+.5), wind=(sin(N.y*17.)*.55+sin(N.y*7.+1.)*.45)*.016; float t=time/480.;
  return blend(textureLod(globe,vec2(fract(lo+t+wind*(x-.5)*2.),la),.4).rgb,textureLod(globe,vec2(fract(lo+t+wind*(y-.5)*2.),la),.4).rgb,abs(2.*x-1.)); }
#endif
vec3 moon(vec3 c,vec3 ro,vec3 rd,vec3 P,float r,vec3 tint,float hid){ vec3 v=P-ro; float t=dot(v,rd), d=length(v-rd*t), w=.0016; if(d>r*1.6) return c; vec3 N=(rd*(t-sqrt(max(r*r-d*d,0.)))-v)/r; float dark=smoothstep(.96,1.04,length(cross(P,L))/R)+step(0.,dot(P,L)); float lit=max(dot(N,L),0.)*min(dark,1.);
  return mix(c,tint*(lit*(.62+.5*soft(N.xy*5.+N.z*3.))+.006),smoothstep(r+w,r-w,d)*hid); }
vec3 scene(vec2 uv,vec2 s){
  vec2 q=M*(s-C); vec3 rd=normalize(F+(vec3(q.x,0.,0.)+q.y*UP)/E); vec3 sk=sliding(sky,uv,s,vec2(.12,-.03)); sk=min(sk+vec3(.75,.96,1.)*motes(s,vec2(-.022,-.008))+vec3(.9,1.,1.)*meteor(s),1.);
  float b=dot(RO,rd), D=b*b-E*E+R*R, l=sqrt(max(E*E-b*b,0.))/R, aa=1.4*fwidth(l); vec3 c=sk; float tp=D>0.?-b-sqrt(D):1e3, solid=smoothstep(1.+aa,1.-aa,l);
  // The rings first: where the ray meets their plane. foot: how much of them one pixel sees, or the finest would shimmer.
  float rr=rd.y<-.001?length((RO+rd*(-RO.y/rd.y)).xz)/R:9.; float foot=min(fwidth(rr)*.5,.2);
  vec3 rc=vec3(0.); float ra=0., front=0.; if(rd.y<-.001){ float t=-RO.y/rd.y; vec3 P=RO+rd*t; float r=length(P.xz)/R; front=step(t,-b); if(r>IN&&r<OUT){ vec4 g=rings_(r,foot);
      // Clumps that run round, the inner ones faster: two copies take turns.
      float x=fract(time/20.), y=fract(x+.5), om=.34*pow(r,-1.5); vec2 p1=rot(om*(x-.5)*20.)*P.xz, p2=rot(om*(y-.5)*20.)*P.xz; float n=mix(soft(p1*9.)*.5+soft(p1*31.)*.5,soft(p2*9.)*.5+soft(p2*31.)*.5,abs(2.*x-1.)), sp=mix(hash(floor(p1*230.)),hash(floor(p2*230.)),abs(2.*x-1.));
      float side=dot(P,L), sh=side<0.?smoothstep(.965,1.035,length(P-L*side)/R):1.; ra=clamp(g.r*(.93+.14*n),0.,1.); rc=mix(vec3(.95,.97,1.),vec3(.42,.86,.98),g.b)*g.g*(.92+.26*n)*(.05+.95*sh); rc*=.90+.22*smoothstep(1.6,0.,length(P.xz-R*2.2*vec2(-.55,-.60))/R); rc+=vec3(.7,.95,1.)*step(.9965,sp)*soft(vec2(time*1.7,sp*9e3))*sh*(1.-smoothstep(2.6,5.,r)*.6); } }
  float behind=ra*(1.-front); c=c*(1.-behind)+rc*behind;
#if !LEFT
  if(l<1.0+aa){ vec3 N=normalize(RO+rd*(D>0.?tp:-b)); float mu=dot(N,L), z=max(dot(N,-rd),0.), t=-N.y/L.y, sh=1.; if(t>0.) sh=1.-.86*rings_(length((N+L*t).xz),.004).r; float day=smoothstep(-.12,.95,mu);
    vec3 g=ball(N); g=g*g*(1.15-.15*g); vec3 col=g*(day*1.25*sh)*mix(vec3(.55,.85,1.),vec3(1.),smoothstep(0.,.5,mu)); col+=vec3(.20,.62,.80)*pow(1.-z,2.6)*smoothstep(-.10,.65,mu)*.75*(.4+.6*sh)+vec3(.003,.009,.014)*g*smoothstep(.5,-.4,mu); // light from the rings on the night side
    float e=fract(time/9.); vec3 st=vec3(sin(floor(time/9.)*2.4)*.35+.35,cos(floor(time/9.)*3.1)*.5,-.75); float fl=exp(-dot(N-normalize(st),N-normalize(st))*260.)*step(.80,soft(vec2(time*7.,1.)))*smoothstep(.25,-.05,mu)*step(e,.45); col+=vec3(.55,.85,1.)*fl*.8; // lightning in the dark
    c=mix(c,pow(clamp(col,0.,1.),vec3(.56)),solid); }
#endif
  float halo=exp(-max(l-1.,0.)*13.)*(1.-solid); vec2 side=normalize(q+1e-4); c=over(c,vec3(.25,.80,1.)*halo*.42*smoothstep(-.35,.8,dot(side,normalize(vec2(L.x,L.y*CO-L.z*SI)))));
  float over_=ra*front; c=c*(1.-over_)+rc*over_;
  float a1=time*W(.060)+2.6, a2=time*W(.0218)+2.95; vec3 P1=R*2.47*vec3(cos(a1),0.,-sin(a1)), P2=R*5.05*vec3(cos(a2),.012,-sin(a2));
  c=moon(c,RO,rd,P1,.0135,vec3(.92,.97,1.),P1.z>0.?1.-solid:1.); c=moon(c,RO,rd,P2,.040,vec3(.70,.80,.86),P2.z>0.?1.-solid:1.); return c; }`;
window.SCENE = { drift: .8, glsl: PLANET, left: { glsl: PLANET } };
