// An icy giant with rings. Here only its sky and the map of its clouds are painted (layer 4: all the way round it, from
// pole to pole); the globe, the rings and their shadows on each other are worked out by the player.
window.SCENE = {
  exposure: 1.0, bloom: .7, stars: 0, params: { deep: '#06263a', sea: '#1c7f9f', ice: '#7fdcec', snow: '#effcff' },
  glsl: `
// Noise stretched along the bands, on a slant, or its upright grid would show as boxes.
vec4 along(vec3 q,float a,float y,float o){ return N3(vec3(q.x*a+q.y*a*1.9+q.z*a*.35,q.y*y+(q.x-q.z)*a*.16,q.z*a-q.y*a*1.5-q.x*a*.28)+o,0.); }
vec3 clouds(vec2 s){ float lo=s.x/1.777778*PI, la=s.y*PI*.5; vec3 p=vec3(cos(la)*cos(lo),sin(la),cos(la)*sin(lo)); float y=p.y;
  // Winds blow along the bands: stretched far along them, folded where two bands rub against each other.
  vec3 w=N3(p*vec3(.35,1.1,.35)+.3,0.).rgb-.5; vec3 q=p; q.y+=w.r*.16; float jet=sin(y*17.+w.b*2.5); vec3 e=along(q,.9,2.6,.1).rgb-.5; q+=vec3(e.x*.10,e.z*.055,e.y*.10)*(1.-.5*jet*jet); vec3 e2=along(q,2.1,5.2,.6).rgb-.5; q+=e2*vec3(.040,.018,.040);
  float yb=q.y, band=.5+.5*sin(yb*15.+1.3*sin(yb*7.+.6)+w.g*1.2), fine=N3(vec3(.3,yb*2.6,.7),0.).r*.55+N3(vec3(.6,yb*6.1,.2),0.).r*.45;
  float st=along(q,.8,7.,.0).g*.5+along(q,2.,15.,.4).g*.5, cu=along(q,2.4,3.3,.2).r;
  float t=.16+band*.34+(fine-.5)*1.0+(st-.62)*1.05+(cu-.5)*.55; 
  // Storms: a great one and its children, wound up.
  for(int k=0;k<7;k++){ float fk=float(k); vec3 h=hash3(vec3(fk*3.+1.,7.,2.)); float slo=h.x*2.*PI, sla=k==0?-.33:(h.y-.5)*1.7, R=k==0?.23:.045+.07*h.z; vec3 c=vec3(cos(sla)*cos(slo),sin(sla),cos(sla)*sin(slo)), ex=normalize(cross(vec3(0,1,0),c)), ey=cross(c,ex); vec2 g=vec2(dot(p-c,ex)*.62,dot(p-c,ey))/R; float l=length(g); if(l>1.6||dot(p,c)<0.) continue;
    float an=atan(g.y,g.x)+3.2*exp(-l*1.2)*l; float sp=N3(vec3(cos(an)*l*.25+fk*.1,sin(an)*l*.25,.3+fk*.2),0.).g*.6+N3(vec3(cos(an)*l*.7,sin(an)*l*.7,.6),0.).g*.4; float arm=.5+.5*sin(an*2.-l*7.); t=mix(t,.30+arm*.22+(sp-.55)*1.5+.35*exp(-l*l*9.),smoothstep(1.35,.55,l)*.9); }
  t=mix(t,.42+(st-.62)*.8,smoothstep(.80,.97,abs(y))*.7); return ramp4(deep,sea,ice,snow,clamp(t,0.,1.05))*1.05; }
vec3 scene(vec2 s,vec2 px){ if(layer>3.5) return clouds(s);
  vec3 d=normalize(vec3(turned(s,.62)*.62,1.)); float a=fbm3(d*.7+.35), b=N3(d*1.4+.2,0.).g*.55+N3(d*3.4+.5,0.).g*.45, cl=smoothstep(.40,.78,a); return night(d,px.y*.62,cl*.8)*vec3(.90,.97,1.)+vec3(.0009,.0018,.0026)+mix(vec3(.004,.030,.046),vec3(.012,.018,.050),smoothstep(.4,.6,N3(d*.5,0.).b))*cl*(.15+2.2*pow(b,4.)); }`
};
