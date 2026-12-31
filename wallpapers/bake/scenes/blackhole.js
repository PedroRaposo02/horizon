// The black hole. Rays are bent for real, step by step, and the gas is a thick, torn volume and not a sheet.
// Units: the horizon is at r = 1. The disk lies in y = 0.
window.SCENE = {
  exposure: 0.88, bloom: 1.0, memory: 0.82,
  params: { dist: 13.5, tilt: 5.2, roll: -15, fov: 45, cx: 0.10, cy: 0.10, rin: 1.75, rout: 7.6, dens: 1.0, spin: 0.22, moon: 1 },
  glsl: `
const float TT=24.; // the gas is the same again after this long, so the pictures make a perfect loop
vec4 gas(vec3 p, float r){ // x: how much, y: how hot its threads are, z: dark dust
  float ph=atan(p.z,p.x)/(2.*PI), H=.045+.060*r, om=1.55*spin*pow(r,-1.5)/(2.*PI);
  float B=0.,F=0.,G=0.,D=0.,nn=0.;
  for(int k=0;k<2;k++){
    // The gas further in turns faster and would wind up for ever: two copies take turns, each starting anew unseen.
    float x=fract(time/TT+float(k)*.5), w=1.-abs(2.*x-1.), id=float(k)*.51+.37;
    if(w<.02) continue;
    float a=ph+om*(x-.5)*TT;
    vec4 b=N3(vec3(a*2.+.18*r,r*.21+id,p.y*.55+id),0.);
    float wr=(b.r-.5), wy=(b.b-.5);
    vec4 f=N3(vec3(a*3.+.22*r+wy*.25,r*.55+wr*.60+id,p.y*1.3+wy*.8),0.);
    vec4 g=N3(vec3(a*5.+wr*.5,r*1.15+wy*1.0+f.r*.40+id,p.y*5.2+wr*1.9+f.b*.5),0.);
    // Strands that lie side by side in depth, so that they do not wash out seen from the edge.
    vec4 e=N3(vec3(a*3.+wy*.35,r*.17+id,p.y/H*.95+wr*1.7+f.b*.55),0.);
    // And fibres that stand upright in the gas, sharp seen from above.
    vec4 q=N3(vec3(a*9.+wy*.8,r*3.1+f.r*.8+wr*.7+id,p.y*.5+id),0.);
    B+=w*(b.r-.5); F+=w*(f.g*.60+f.r*.40-.577); G+=w*(e.g*.46+q.g*.36+q.a*.10+g.r*.08-.602); // the mean of the ridges is .62 D+=w*(b.b*.45+f.b*.55-.5); nn+=w*w;
  }
  float s=1./sqrt(max(nn,.2)); B*=s; F*=s; G*=s; D*=s;
  // Broad rings, light and dark, that hold all the way round.
  float ring=N3(vec3(.31,r*.36,.77),0.).r-.5; ring+=.6*(N3(vec3(.11,r*1.05,.2),0.).r-.5);
  float y=p.y+(B*.9+F*.55)*H*1.7, v=exp(-y*y/(H*H));
  float edge=smoothstep(rin*.82,rin*1.35,r)*(1.-smoothstep(rout*.48,rout*1.02,r-B*3.4-F*1.2));
  float d=.15+ring*2.5+B*2.6+F*2.6+G*5.6;
  d=smoothstep(.0,.62,d);
  float heat=clamp(.24+F*2.8+G*5.4+ring*2.0+B*1.3,0.,1.9);
  return vec4(d*v*edge*1.5,heat,smoothstep(.02,.26,D)*v*edge,0.);
}
vec3 fire(float t){ // cold to hot: ember, amber, gold, cream, white
  vec3 c=mix(vec3(.10,.008,.001),vec3(.75,.085,.006),smoothstep(0.,.26,t));
  c=mix(c,vec3(1.0,.20,.016),smoothstep(.18,.50,t)); c=mix(c,vec3(1.0,.40,.075),smoothstep(.46,.88,t));
  return mix(c,vec3(1.0,.70,.36),smoothstep(.88,1.7,t)); }
vec3 sky(vec3 d,float px){
  vec3 c=vec3(0.); 
  // A milky way: blue dust, brown lanes, and grains of light where it is thick.
  vec3 m=d; m.xy=rot(.95)*m.xy; float band=exp(-pow(m.y*2.3+.25*(fbm3(d*.35)-.5),2.)*2.2);
  float a=fbm3(d*.55+.2), b=fbm3(d*1.35+.6), l=N3(d*.8+.4,0.).g;
  float cloud=smoothstep(.40,.85,a*.6+b*.55)*band, lane=smoothstep(.50,.80,l)*band;
  c+=(vec3(.020,.030,.066)*cloud+vec3(.055,.026,.015)*cloud*smoothstep(.45,.7,b)*.8)*(1.-.8*lane);
  c+=vec3(.0012,.0015,.003);
  c+=starsAt(d,18.,.12,px)+starsAt(d.zxy,44.,.20,px)*.55+starsAt(d.yzx,110.,.30,px)*(.22+.8*cloud)+starsAt(d,230.,.42,px)*(.10+.9*cloud);
  return c; }
// Which way, and how fast, the gas that one sees moves across the screen: three rays side by side tell how the bent
// light maps the screen onto the gas. xy: movement per second in units of s, z: how much gas hides the sky.
void stepRay(inout vec3 p,inout vec3 v,float h2,float ds){ float r=length(p); vec3 a=-1.5*h2*p/pow(r,5.),vm=v+a*ds*.5; p+=vm*ds; v=vm-1.5*h2*p/pow(length(p),5.)*ds*.5; }
vec3 flow(vec2 s0){
  float ti=radians(tilt),tf=tan(radians(fov)*.5),e=.0015; vec3 ro=dist*vec3(0.,sin(ti),-cos(ti)),f=normalize(-ro),rt=normalize(cross(vec3(0,1,0),f)),up=cross(f,rt);
  vec3 p[3],v[3]; float h2[3]; for(int k=0;k<3;k++){ vec2 s=turned(s0+vec2(k==1?e:0.,k==2?e:0.),tf)-vec2(cx,cy)*2.; s=rot(radians(roll))*s; p[k]=ro; v[k]=normalize(f+(s.x*rt+s.y*up)*tf); vec3 h=cross(p[k],v[k]); h2[k]=dot(h,h); }
  vec2 sum=vec2(0.); float T=1.;
  for(int i=0;i<260;i++){ float r=length(p[0]),rc=length(p[0].xz),Hm=(.045+.060*rc)*2.2,ds=max(.018,.12*(r-.72));
    if(rc<rout*1.25){ float gap=abs(p[0].y)-Hm; if(gap>0.) ds=min(ds,max(.05*rc,gap/max(abs(v[0].y),.08)*.8)); else ds=min(ds,.03+.022*rc); }
    ds*=.9+.2*rnd(); for(int k=0;k<3;k++) stepRay(p[k],v[k],h2[k],ds);
    r=length(p[0]); if(r<1.03||(r>dist*1.02&&dot(p[0],v[0])>0.)) break; rc=length(p[0].xz);
    float H=.045+.060*rc, den=exp(-p[0].y*p[0].y/(H*H))*smoothstep(rin*.82,rin*1.3,rc)*(1.-smoothstep(rout*.6,rout*1.1,rc));
    if(den>.004){ float A=1.-exp(-den*4.5*ds); vec3 V=1.55*spin*pow(rc,-1.5)*vec3(p[0].z,0.,-p[0].x), a=(p[1]-p[0])/e,b=(p[2]-p[0])/e,c=v[0];
      float D=dot(a,cross(b,c)); vec2 m=vec2(dot(V,cross(b,c)),dot(a,cross(V,c)))/(abs(D)<1e-5?1e-5:D); float l=length(m); m*=min(1.,.30/max(l,1e-5));
      sum+=T*A*m; T*=1.-A; } if(T<.01) break; }
  return vec3(sum/max(1.-T,1e-3),1.-T); }
vec3 scene(vec2 s,vec2 px){
  if(layer>2.5) return flow(s);
  vec2 s0=s; s=turned(s,tan(radians(fov)*.5)); s-=vec2(cx,cy)*2.; s=rot(radians(roll))*s; float ti=radians(tilt);
  vec3 ro=dist*vec3(0.,sin(ti),-cos(ti)), f=normalize(-ro), rt=normalize(cross(vec3(0,1,0),f)), up=cross(f,rt);
  float tf=tan(radians(fov)*.5); vec3 v=normalize(f+(s.x*rt+s.y*up)*tf), p=ro, h=cross(p,v); float h2=dot(h,h);
  vec3 col=vec3(0.); float T=1.; bool fell=false; float j=rnd(), turn=0.; vec3 v0=v;
  for(int i=0;i<190;i++){
    float r=length(p), rc=length(p.xz), Hm=(.045+.060*rc)*2.6;
    float ds=max(.018,.17*(r-.72));
    if(rc<rout*1.25){
      float gap=abs(p.y)-Hm;
      if(gap>0.) ds=min(ds,max(.05*rc,gap/max(abs(v.y),.08)*.8)); else ds=min(ds,.026+.021*rc);
    }
    ds*=(i==0?j:1.)*.93+.14*rnd();
    vec3 a=-1.5*h2*p/pow(r,5.), vm=v+a*ds*.5, pn=p+vm*ds; float r2=length(pn);
    v=vm-1.5*h2*pn/pow(r2,5.)*ds*.5; vec3 m=mix(p,pn,rnd()); p=pn;
    if(r2<1.02){ fell=true; break; }
    float rm=length(m.xz);
    if(!(layer>1.5&&layer<2.5) && abs(m.y)<(.045+.060*rm)*2.6 && rm>rin*.8 && rm<rout*1.25){
      vec4 g=gas(m,rm);
      if(g.x+g.z>.004){
        float be=min(.60,sqrt(.5/max(rm-1.,.55))); vec2 tg=vec2(m.z,-m.x)/rm;
        float mu=dot(normalize(-v).xz,tg)*be, dop=sqrt(1.-be*be)/(1.-mu)*sqrt(1.-1./max(rm,1.25));
        dop=pow(dop*1.16,.86); float base=pow(rin/rm,.62);
        float t=base*(.16+.84*g.y)*mix(.52,1.22,smoothstep(.0,1.1,g.y))*pow(dop,1.15);
        // Thick enough to have a surface: one sees threads and shadows, and not the mean of them all.
        float sigma=(g.x*14.+g.z*12.)*dens;
        vec3 em=fire(t)*(.03+3.3*pow(t,2.6))*pow(dop,1.15)*g.x*14./max(g.x*14.+g.z*12.,1e-3);
        em*=1.+2.4*smoothstep(.2,-.5,dot(normalize(v),v0))*smoothstep(3.4,2.,rm)*1.3; // the ring of light that went round
        float A=exp(-sigma*ds); col+=T*em*(1.-A); T*=A;
      }
    }
    if(T<.012) break;
    if(r2>dist*1.02 && dot(p,v)>0.) break;
  }
  if(layer>.5&&layer<1.5) return col;
  if(layer>1.5) col=vec3(0.);
  if(layer>1.5&&!fell) T=1.;
  if(!fell && T>.012){
    vec3 d=normalize(v); float bend=length(d-v0); float w=px.y*tf*(1.+bend*2.5);
    // A pixel close to the ring looks at a large piece of sky: its stars would only flicker.
    col+=T*sky(d,w)*(1.-smoothstep(.8,1.5,bend));
  }
  if(moon>0.){ // a small world in front of it all, to show how large the rest is
    vec2 c=s0-vec2(-.93+.012*0.,-.46); float R=.070,l=length(c)/R;
    if(l<1.35){
      vec2 L=normalize(vec2(cx,cy)*2.-vec2(-.93,-.46)); float z=sqrt(max(1.-l*l,0.)); vec3 N=vec3(c/R,z);
      float lit=max(dot(N,normalize(vec3(L,-.55))),0.), tex=N3(N*.33+.2,0.).r*.6+N3(N*1.1,0.).g*.4;
      vec3 S=vec3(1.,.60,.30)*lit*(.25+1.1*tex)*1.5+vec3(.004,.005,.008)*tex;
      float cov=smoothstep(1.+px.y/R,1.-px.y/R,l); col=mix(col,S,cov);
      float at=exp(-max(l-1.,0.)*16.)*(1.-cov)*pow(max(dot(normalize(c),L),0.),2.); col+=vec3(.9,.45,.22)*at*.45;
    }
  }
  return col; }`
};
