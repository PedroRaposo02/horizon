// A crimson nebula: towers of dust in front of glowing gas, their edges burning away in the light of a hidden star.
window.SCENE = {
  exposure: 1.25, bloom: 1.5, stars: 0, params: { deep: '#3a0208', red: '#d3121f', hot: '#ff5a2e', pale: '#ffd2a6' },
  glsl: `
const vec3 SUN=vec3(1.75,1.35,7.4);
float tower(vec3 p,float sx,float z0,float w,float top,float lean){ // like a finger: a leaning column with a round tip
  float k=z0*.62, y=p.y/k, x=(sx+lean*(y+1.)+.07*sin(y*5.+sx*9.))*k, h=clamp((top-y)/1.6,0.,1.); float r=w*k*(.40+1.05*pow(h,.75));
  vec2 q=vec2(p.x-x,(p.z-z0)*.85); float up=max(y-(top-w*.5),0.)*k; return length(vec3(q,up))-r; }
float dust(vec3 p){
  float d=1e3; d=min(d,tower(p,-.92,4.3,.150,.50,.16)); d=min(d,tower(p,-.50,4.8,.085,.05,.10)); d=min(d,tower(p,-1.42,4.0,.100,-.20,.12)); d=min(d,tower(p,1.42,3.7,.150,.18,-.10)); d=min(d,tower(p,.98,4.6,.070,-.32,-.05)); d=min(d,tower(p,.15,5.2,.060,-.42,.05));
  d=min(d,tower(p,-2.72,4.4,.115,.02,.12)); d=min(d,tower(p,-3.30,4.0,.130,-.25,.08)); d=min(d,tower(p,-2.25,5.0,.060,-.36,.10));
  float g=(p.y/(p.z*.62)+.80)*p.z*.45; d=min(d,g+smoothstep(6.,8.,p.z)*3.); if(d>1.1) return d;
  vec3 w=N3(p*.21,0.).rgb-.5; vec4 a=N3(p*vec3(.46,.30,.46)+w*.30,0.), b=N3(p*vec3(1.25,.85,1.25)+w*.5,0.), c=N3(p*vec3(3.1,2.3,3.1)+a.rgb*.6,0.);
  return d-(a.r-.5)*.62-(b.r-.5)*.30-(b.g-.62)*.16-(c.r-.5)*.13-(c.g-.62)*.06; }
float gas(vec3 p,out float ridge){ vec3 w=N3(p*.09+.3,0.).rgb-.5,q=p+w*3.; vec4 a=N3(q*.12,0.),b=N3(q*.33+w*.3,0.),c=N3(q*.92+w*.6,0.); ridge=a.g*.36+b.g*.38+c.g*.26; return (a.r-.5)*2.2+(b.r-.5)*1.5+(ridge-.60)*1.7+.28; }
vec3 scene(vec2 s,vec2 px){
  vec3 rd=vec3(s*.62,1.); vec3 col=vec3(0.); float T=1., depth=0., z=2.2+rnd()*.05;
  for(int i=0;i<210;i++){
    vec3 p=rd*z; float ds=z<7.?.030:.16; vec3 tl=SUN-p; float r=length(tl); vec3 l=tl/r;
    if(z<7.){ float d=dust(p); if(d>.30){ ds=min(d*.55,.35); } else {
      float den=smoothstep(.015,-.05,d); if(den>.003){
        float s1=dust(p+l*.05), s2=dust(p+l*.15), s3=dust(p+l*.38), lit=exp(-3.*smoothstep(.015,-.05,s1)-5.*smoothstep(.02,-.08,s2)-5.*smoothstep(.02,-.10,s3)); lit*=.12+1.5*smoothstep(-.01,.06,s1-d); lit*=smoothstep(-.98,-.55,p.y/(p.z*.62))*.85+.15;
        float near=1./(1.+.11*r*r), fuzz=smoothstep(-.03,.012,d);
        vec3 em=mix(red,hot,min(lit*.9,1.))*(lit*1.9*near)+pale*lit*fuzz*.9*near+deep*.020*(.5+N3(p*1.1,0.).r); float A=1.-exp(-den*60.*ds); col+=T*em*A*1.25; depth+=T*A*z; T*=1.-A; } } }
    else { float ridge,d=gas(p,ridge); float den=smoothstep(.0,.9,d), g=1./(1.05+r*r*.13), t=clamp(g*.80*(.30+ridge)+.12*ridge,0.,1.1);
      vec3 em=ramp4(deep*.8,red,hot,pale,t)*(.10+1.25*g)*(.10+3.4*pow(clamp(ridge,0.,1.),4.2)); float A=1.-exp(-den*.95*ds); col+=T*em*A*1.8+T*ds*red*.010*g; depth+=T*A*z; T*=1.-A*.75; }
    z+=ds; if(T<.015||z>14.) break; }
  if(layer>2.5) return vec3(depth/max(1.-T,1e-3),1.-T,0.);
  if(layer>1.5){ col=vec3(0.); T=1.; }
  vec3 d=normalize(vec3(turned(s,.62)*.62,1.)); if(layer<.5||layer>1.5) col+=T*(night(d,px.y*.62,.6)*1.1+vec3(.003,.0006,.001)); return col; }`
};
