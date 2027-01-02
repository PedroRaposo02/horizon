window.LOOK = {"name":"cat"};
// Coordinates are in the original panorama, including the hidden strip between the displays.
(()=>{
const shared = `
vec2 pxUV(vec2 d){ return d*vec2(1./2120.,-1./742.); }
float oval(vec2 p,float x,float y,float a,float b){
 vec2 q=(p-vec2(x,y))/vec2(a,b);return 1.-smoothstep(.20,1.,dot(q,q));
}
float wave(float rate,float phase){return sin(time*W(rate)+phase);}
float pulse(float t,float spread){return exp(-t*t/(spread*spread));}
vec3 scene(vec2 uv,vec2 s){
 vec2 p=vec2((s.x+3.94)*2120./5.72,(1.-s.y)*371.);
 float x=p.x,y=p.y;uv=vec2(p.x/2120.,1.-p.y/742.);
`;
const scenes={
dragon:`

 float cloud=1.-smoothstep(1020.,1370.,x);
 float f=wave(.59,.005*x),g=wave(.82,.008*x+.007*y);
 float drift=cloud*smoothstep(200.,500.,y);
 vec2 d=vec2(4.*g,10.*f+2.*g)*drift;
 vec3 c=texture(pic,uv+pxUV(d)).rgb;
 float gleam=.5+.5*wave(.84,.006*x+.003*y);
 c*=.81+.22*gleam+.14*soft(s*3.+vec2(.17*time,0.));
 c+=oval(p,1469.,278.,36.,17.)*vec3(.18,.077,.01)*gleam;
 return over(c,vec3(.46,.69,1.)*motes(s,vec2(-.008,.01))*.51+vec3(.33,.56,.8)*meteor(s)*.66);
`,
cat:`
 float breathe=wave(1.52,0.);
 float tick=pulse(mod(time,8.)-3.,.29)*wave(23.,0.);
 vec2 d=vec2(0.,3.8*breathe*oval(p,1320.,448.,476.,233.));
 d.x+=8.*tick*oval(p,1728.,379.,85.,108.)-5.*tick*oval(p,2059.,511.,92.,74.);
 vec3 c=texture(pic,uv+pxUV(d)).rgb;
 if(x<511.){
  float w=1.-smoothstep(393.,508.,x);
  vec2 pivot=vec2(350.,664.);
  float a=(.135*wave(1.01,0.)+.035*wave(2.02,.7))*(1.-smoothstep(550.,666.,y));
  vec2 pt=pivot+rot(a)*(p-pivot);
  vec2 t=uv+pxUV(pt-p);
  vec3 tail=mix(texture(city,uv).rgb,texture(pic,t).rgb,texture(matte,t).r);
  c=mix(c,tail,w);
 }
 float blink=smoothstep(.0,.45,mod(time,9.))* (1.-smoothstep(.65,1.22,mod(time,9.)));
 vec2 a=p-vec2(1760.,558.),b=p-vec2(1883.,611.);
 float eyes=max(oval(vec2(a.x,a.y-.68*a.x),0.,0.,48.,18.),oval(vec2(b.x,b.y-.15*b.x),0.,0.,51.,15.));
 float lid=max(abs(a.y-.68*a.x)*step(abs(a.x),42.),abs(b.y-.15*b.x)*step(abs(b.x),45.));
 c=mix(c,vec3(.045,.037,.091),eyes*smoothstep(0.,.16,blink)*smoothstep(11.-13.*blink,13.-13.*blink,lid));
 c*=1.+.06*wave(.65,x*.005);
 return over(c,vec3(.64,.48,.93)*motes(s,vec2(.005,.015))*.32);
`,
sitting:`

 float hair=oval(p,1830.,402.,58.,97.);
 float chest=oval(p,1766.,420.,101.,96.);
 float curtain=(1.-smoothstep(530.,673.,x))*(1.-smoothstep(340.,487.,y))*smoothstep(28.,244.,y)*(1.-oval(p,418.,410.,112.,95.));
 vec2 d=hair*vec2(5.*wave(.94,-y*.016),2.*wave(1.23,y*.009));
 d+=vec2(1.4,2.4)*chest*wave(1.34,.4);
 d.y+=curtain*(16.*wave(.79,x*.009)+3.*wave(1.58,x*.017));
 vec3 c=texture(pic,uv+pxUV(d)).rgb;
 float sky=smoothstep(814.,840.,x)*(1.-smoothstep(1300.,1327.,x))*smoothstep(12.,60.,y)*(1.-smoothstep(415.,450.,y));
 c+=vec3(.45,.7,1.)*sky*meteor(s)*.6;
 float windowLight=.5+.5*wave(.54,x*.002);
 c*=.77+.22*windowLight+.11*curtain*wave(1.05,x*.01);
 c+=vec3(.038,.049,.12)*windowLight*oval(p,414.,409.,300.,169.);
 return over(c,vec3(.88,.7,.96)*motes(s,vec2(.024,.009))*.43);
`,
thread:`
 float u=clamp((x-443.)/997.,0.,1.);
 float arc=mix(521.,509.,u)+473.*u*(1.-u);
 float band=1.-smoothstep(18.,72.,abs(y-arc));
 vec2 d=vec2(0.,band*sin(u*3.141593)*(8.*wave(1.15,0.)+2.6*wave(2.30,u*6.28)));
 d.x+=oval(p,217.,557.,65.,74.)*8.*wave(1.3,y*.02);
 d.y+=oval(p,1946.,413.,194.,186.)*6.*wave(.98,x*.018);
 d+=oval(p,1367.,248.,139.,148.)*vec2(4.,6.)*wave(1.1,y*.02+x*.011);
 vec3 c=texture(pic,uv+pxUV(d)).rgb;
 c.r+=smoothstep(.08,.31,c.r-c.b)*.18*wave(1.4,-x*.009);
 float snow=0.;
 for(int i=0;i<3;i++){
  float l=float(i),n=3.5+l*2.7;
  vec2 q=(s+vec2(.043,.126)*time/(1.+l*.64))*n+13.*l;
  vec2 cell=floor(q),f=q-cell-.5;
  float h=hash(cell+7.);
  f-=vec2(.22*wave(.92,h*37.)+.28*(h-.5),.64*(hash(cell)-.5));
  snow+=(1.-smoothstep(.005,.026+.012*h,length(f)))*(.18+.55*h)/(1.+l*.55);
 }
 return over(c,min(vec3(.84,.92,1.)*snow,1.));
`};
const glsl=shared+scenes[window.LOOK.name]+'}';
window.SCENE={drift:0,glsl,left:{glsl,share:['pic', 'city', 'matte']}};
})();
