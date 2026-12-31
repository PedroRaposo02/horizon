// A violet nebula, seen from inside: clouds lit by young stars, with dark dust in front.
window.SCENE = {
  exposure: 1.55, bloom: 1.7, stars: 0, memory: 0.8,
  params: { cold: '#2b3fe0', body: '#8f35ea', warm: '#ff5a9e', light: '#ffd9f4' },
  glsl: `
float cloud(vec3 p,out float ridge){
  vec3 w=N3(p*.11+vec3(0.,time*.0009,0.),0.).rgb-.5; vec3 q=p+w*2.6;
  vec4 a=N3(q*.16+vec3(time*.0008,0.,0.),0.), b=N3(q*.43+w*.25,0.), c=N3(q*1.15+w*.5,0.);
  ridge=a.g*.40+b.g*.38+c.g*.22;
  return (a.r-.5)*2.5+(b.r-.5)*1.5+(ridge-.55)*1.5+(c.b-.5)*.75; }
vec3 scene(vec2 s,vec2 px){
  s=turned(s,.62); vec3 rd=normalize(vec3(s*.62,1.)), ro=vec3(1.3+sin(time*.006)*.25,.4,time*.006);
  rd.xy=rot(.32)*rd.xy;
  vec3 L1=ro+vec3(1.5,.75,6.2), L2=ro+vec3(-3.4,-1.5,8.6);
  vec3 col=vec3(0.); float depth=0., T=1., z=.9+rnd()*.24;
  for(int i=0;i<52;i++){
    vec3 p=ro+rd*z; float ds=.13+.028*z, ridge; vec3 d1=p-L1, d2=p-L2; float r1=length(d1), r2=length(d2);
    // The young stars have blown a hollow around themselves, with a bright wall.
    float hollow=smoothstep(2.1,.4,r1)*1.05+smoothstep(1.7,.3,r2)*.9, d=cloud(p,ridge)+.02-hollow;
    float side=smoothstep(.2,2.6,abs(dot(p-ro,vec3(.32,.95,0.))-.15*z*0.)-.25*z); d-=side*.55;
    float dens=smoothstep(.02,.55,d);
    if(dens>.003){
      float e; float sh=cloud(p-normalize(d1)*.38,e)-.0; float lit=clamp(.60+(d-sh)*2.2,.03,1.8);
      float g1=1./(.35+r1*r1*.30), g2=.62/(.35+r2*r2*.30);
      vec3 c=mix(cold*.60,body,smoothstep(.10,.62,g1+g2+ridge*.35-.16)); c=mix(c,warm,smoothstep(.42,1.15,(g1+g2)*(.45+ridge*.95))); c=mix(c,light,smoothstep(1.1,2.6,g1+g2)*.8);
      float front=smoothstep(3.3,1.2,z); // near clouds are dust without light
      vec3 em=c*(.085+1.55*(g1+g2)*lit*lit)*(.16+3.4*pow(clamp(ridge,0.,1.),3.6))*(1.-front*.93);
      float sig=dens*(2.6+front*3.), A=exp(-sig*ds*1.7); col+=T*em*(1.-A)*1.9; depth+=T*(1.-A)*z; T*=A; }
    // Thin glowing gas between the clouds
    col+=T*ds*(body*.016+warm*.020*smoothstep(3.6,0.,r1)+cold*.03*smoothstep(4.,0.,r2));
    z+=ds; if(T<.02||z>15.) break; }
  if(layer>2.5) return vec3(depth/max(1.-T,1e-3),1.-T,0.);
  if(layer>1.5) { col=vec3(0.); T=1.; }
  col+=(layer>1.5?0.:T)*(cold*.030*(.3+N3(rd*.6,0.).r)+vec3(.001,.001,.003));
  if(layer>.5&&layer<1.5) return col;
  vec3 d=rd; col+=T*(starsAt(d,20.,.16,px.y*.62)*1.4+starsAt(d.yzx,48.,.26,px.y*.62)*1.1+starsAt(d.zxy,120.,.40,px.y*.62))*1.1;
  if(layer<.5) for(int k=0;k<2;k++){ vec3 q=normalize((k==0?L1:L2)-ro); q.xy=rot(-.32)*q.xy; vec2 c=s-q.xy/q.z/.62; float l=length(c), b=k==0?1.:.5;
    float cr=exp(-abs(c.x)*140.)*exp(-abs(c.y)*9.)+exp(-abs(c.y)*140.)*exp(-abs(c.x)*9.);
    col+=b*light*(.0010/(l*l+.00006)*.45+cr*.9*b+exp(-l*7.)*.10)*(.35+.65*T); }
  return col; }`
};
