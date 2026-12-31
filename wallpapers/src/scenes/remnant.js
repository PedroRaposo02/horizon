// One picture of the threads, that billow and breathe. Light runs outward through them from the tiny star that is left in the middle.
const SHELL = `
const vec2 C=vec2(.42,.04);
vec3 scene(vec2 uv,vec2 s){
  vec2 d=s-C; float l=length(d); vec2 D=d/max(l,.01);
  // One copy only, so that every thread stays a single sharp line: it billows and breathes.
  vec2 n1=vec2(soft(s*2.6+vec2(time*.085,0.)),soft(s*2.6+vec2(5.,-time*.080)))-.5, n2=vec2(soft(s*7.+vec2(-time*.16,3.)),soft(s*7.+vec2(8.,time*.15)))-.5;
  vec2 go=(n1*.085+n2*.016)*smoothstep(.03,.4,l)+d*(.022*sin(time*W(.21))+.010*sin(time*W(.53)-l*3.))/max(1.,l); vec3 c=texture(gas,uv-go*glide).rgb;
  float w1=soft(vec2(l*4.2-time*.55,9.)+D*vec2(.5,1.3)), w2=soft(vec2(l*9.-time*1.1,2.)+D*vec2(1.,3.)), w3=soft(s*3.1+vec2(time*.12,-time*.08)), far=smoothstep(1.2,1.7,l);
  float k=.60+.42*w1+.22*w2*w2+.24*w3; c*=mix(k,.55+.95*w1,far); vec3 lit=max(c-textureLod(gas,uv,4.).rgb*1.1,0.); c+=lit*.9*pow(soft(s*21.+vec2(time*.9,-time*.6)),3.); // glints on the threads
  // What is left of the star: it turns, and at every turn a ring of light sets out.
  float beat=pow(.5+.5*sin(time*W(2.1)),6.), r=fract(time/6.)*1.25; c=over(c,min(vec3(.80,1.,1.)*(exp(-l*l*16000.)*(.8+.5*beat)+exp(-l*30.)*(.22+.20*beat)),1.)); c*=1.+.38*exp(-pow((l-r)*9.,2.))*(1.-r/1.25);
  vec3 sk=sliding(sky,uv,s,vec2(.15,-.05))*(1.-smoothstep(.05,.40,dot(c,vec3(.33)))); sk+=mix(vec3(1.,.45,.62),vec3(.5,1.,.96),hash(floor(s*5.)))*motes(s,vec2(-.024,.010))+vec3(.9,1.,1.)*meteor(s); return over(min(c,1.),min(sk,1.)); }`;
window.SCENE = { glsl: SHELL, left: { glsl: SHELL } };
