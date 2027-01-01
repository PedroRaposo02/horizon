// A red quasar: the heart of a far galaxy. The same bent light as in blackhole.js (loaded before this file), seen from
// four times as far and nearly from above its rim, wrapped in torn red dust. The jets are drawn by the player.
{ const s = window.SCENE; Object.assign(s, { exposure: .82, bloom: 1.9 }); Object.assign(s.params, { dist: 40, tilt: 17, roll: 74, cx: .25, cy: .07, rin: 1.9, rout: 9.5, dens: .55, moon: 0 });
  const cut = (a, b, to) => { const i = s.glsl.indexOf(a), j = s.glsl.indexOf(b, i); if (i < 0 || j < 0) throw Error(a); s.glsl = s.glsl.slice(0, i) + to + s.glsl.slice(j); };
  const put = (a, b) => { if (s.glsl.split(a).length !== 2) throw Error(a); s.glsl = s.glsl.replace(a, () => b); };
  put('ds*=(i==0?j:1.)*.93+.14*rnd();', 'ds*=layer>1.5&&layer<2.5?1.:(i==0?j:1.)*.93+.14*rnd();'); // the sky must not shake
  put('r-B*3.4-F*1.2', 'r-B*8.5-F*4.0'); put('float d=.15+ring*2.5+B*2.6+F*2.6+G*5.6;', 'float d=-.06+ring*3.4+B*3.8+F*3.6+G*6.4;');
  put('H=.045+.060*r, om=', 'H=.05+.105*r, om=');
  cut('vec3 fire(float t){', 'vec3 sky(', `vec3 fire(float t){ vec3 c=mix(vec3(.050,.001,.002),vec3(.62,.018,.014),smoothstep(0.,.28,t)); c=mix(c,vec3(1.,.050,.030),smoothstep(.20,.55,t)); c=mix(c,vec3(1.,.17,.105),smoothstep(.50,.95,t)); return mix(c,vec3(1.,.66,.54),smoothstep(.90,1.6,t)); }
`);
  cut('vec3 sky(vec3 d,float px){', '// Which way, and how fast', `vec3 sky(vec3 d,float px){ float a=fbm3(d*.62+.12),b=fbm3(d*1.5+.6),l=N3(d*.9+.4,0.).g*.5+N3(d*2.3+.1,0.).g*.5; float cl=smoothstep(.40,.80,a*.65+b*.45); return vec3(.0022,.0008,.0011)+vec3(.085,.0060,.0085)*cl*(.10+2.6*pow(l,4.5))+night(d,px,cl)*vec3(1.,.90,.86); }
`);
  // The dust around it all: a thick torn ring that hides the sky and glows where the core lights it. Layer 4: the jet's
  // gas, laid out flat (it repeats from left to right). Layer 5: the cloud where the jet ends.
  cut('vec3 scene(vec2 s,vec2 px){', 'vec2 s0=s;', `
vec3 jet(vec2 s){ float x=s.x/1.777778*.5+.5, v=s.y; vec3 c=vec3(0.); for(int k=0;k<4;k++){ float fk=float(k), a=N3(vec3(x*(1.+fk),.13*fk+.1,.3),0.).r-.5, b=N3(vec3(x*(2.+fk*2.),.21*fk+.5,.7),0.).b-.5; float y=v+a*(.30+.20*fk)+b*.26; float n=N3(vec3(x*(1.+mod(fk,2.))+b*.05,y*.42+fk*.3,.4),0.).g*.5+N3(vec3(x*(2.+fk),y*.95+a*.4+fk*.2,.8),0.).g*.5, w=.05+.10*fk;
    c+=mix(vec3(1.,.62,.44),vec3(.95,.055,.035),clamp(fk*.42+abs(v)*.6,0.,1.))*(exp(-y*y/(w*w))*(.25+2.6*pow(n,4.))+exp(-y*y/(w*w*.012))*.55*smoothstep(.40,.62,N3(vec3(x*(2.+fk),fk*.2,.1),0.).r))/(1.+fk*.9); }
  for(int k=0;k<5;k++){ float cx=(float(k)+.5+.7*(hash(vec2(float(k),4.))-.5))*.2, dx=abs(x-cx); dx=min(dx,1.-dx)*26.; float r=length(vec2(dx+N3(vec3(x*4.,v*.5,.2),0.).r*.9-.45,v*7.+N3(vec3(x*3.,v*.4,.7),0.).b*1.6-.8)); c+=vec3(1.,.50,.36)*exp(-r*r*.8)*(.3+1.1*pow(N3(vec3(x*3.,v*.9,.5),0.).g,2.)); } return c*smoothstep(1.,.62,abs(v)); }
vec3 lobe(vec2 s){ vec2 q=s-vec2(-3.02,-.53); vec3 w=N3(vec3(q*.42,.3),0.).rgb-.5, w2=N3(vec3(q*1.1+w.xy*.4,.6),0.).rgb-.5; q+=w.xy*.62+w2.xy*.20; float l=length(q*vec2(.80,1.45)), a=N3(vec3(q*.55+w2.xy*.2,.2),0.).g, b=N3(vec3(q*1.25+w.xy*.4,.5),0.).g, c=N3(vec3(q*2.9,.8),0.).g; float f=a*.40+b*.36+c*.24, body=smoothstep(.72,.05,l+(.62-f)*1.1); float t=body*(.18+pow(clamp((f-.42)*2.5,0.,1.3),2.2)); t+=exp(-dot(s-vec2(-3.12,-.545),s-vec2(-3.12,-.545))*30.)*.55*(.3+f); return fire(t*.95)*t*.95*smoothstep(-1.93,-2.25,s.x); }
vec3 scene(vec2 s,vec2 px){
  if(layer>2.5&&layer<3.5) return flow(s);
  if(layer>3.5) return layer<4.5?jet(s):lobe(s);
  `);
}
