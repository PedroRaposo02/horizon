// A woman in white before an ivory black hole, over a still sea. The gas of the disk streams around the hole, the clouds
// roll, and the sea is made here: it mirrors the sky above it, bent by waves. Her hair and dress follow a wind that was
// simulated beforehand: small maps (wind) say where every part of her sharp picture is at each moment of a 24 s loop.
const IVORY = `
const vec2 AT=vec2(.58,.30); const float HZ=-.42, WL=-.755; const vec4 BOX=vec4(.1380,-.7677,.8022,.7478); // left, bottom, width, height of her picture
vec2 along(vec2 p,vec4 f,float t){ float a=f.w*t, k=a*a<1e-4?1.:sin(a)/a, n=a*a<1e-4?a*.5:(1.-cos(a))/a; return p+t*(f.xy*k+vec2(-f.y,f.x)*n)*glide; }
// Everything above the horizon. soft_: how much calmer and softer, for the mirror image
vec3 above(vec2 uv,vec2 s,float soft_){
  vec4 f=texture(flow,uv); float x=fract(time/9.), y=fract(x+.5); vec3 c=blend(texture(back,along(uv,f,-(x-.5)*9.),soft_).rgb,texture(back,along(uv,f,-(y-.5)*9.),soft_).rgb,abs(2.*x-1.));
  // Brighter and darker stretches that run with the gas: straight in front of the hole, around it above and below
  vec2 d=s-AT, q=mat2(.9914,.1305,-.1305,.9914)*d; float r=length(d), a=atan(d.y,d.x), straight=max(smoothstep(.10,.02,q.y)*smoothstep(-.34,-.22,q.y),smoothstep(.75,1.05,r));
  float h1=straight>0.?soft(vec2(q.x*1.6+time*.20,q.y*9.))*.6+soft(vec2(q.x*4.4+time*.46,q.y*21.+4.))*.4:.5, h2=straight<1.?soft(vec2(a*2.3-time*.30,r*8.))*.6+soft(vec2(a*5.5-time*.62,r*19.+7.))*.4:.5;
  float k_=mix(1.,.62+.78*mix(h2,h1,straight),smoothstep(.1,.7,f.z)); c=dim(c,mix(k_,min(k_,1.),smoothstep(.55,.85,c.g)),vec3(.97,.93,.88));
  if(soft_<.5) c=over(c,flicker(texture(sky,uv).rgb,textureLod(sky,uv,4.).rgb*1.25,s*37.));
  // The clouds: each part rolls in its own time, more so at the top
  float up=s.y-HZ; if(up<.62){ vec2 n=vec2(soft(s*2.3+vec2(time*.050,0.)),soft(s*2.3+vec2(7.,-time*.045)))-.5, m=vec2(soft(s*7.+vec2(-time*.09,3.)),soft(s*7.+vec2(1.,time*.08)))-.5; vec2 p=uv+(n*vec2(.095,.050)+m*vec2(.020,.014)+vec2(sin(time*W(.031))*.020,0.))*smoothstep(0.,.16,up)*glide;
    vec3 k=texture(clouds,p,soft_).rgb*(.90+.22*soft(s*1.9+vec2(time*.16,5.))); float h=texture(cover,p,soft_).r; c=sqrt(c*c*(1.-h)+k*k); }
  return c; }
#ifdef HAS_wind
// Her picture at p (0 to 1 inside BOX), as light times cover, and the cover. Dress and hair each follow their own map.
vec4 her(vec2 p,float l){ if(p.x<0.||p.y<0.||p.x>1.||p.y>1.) return vec4(0.);
  float t=fract(time/24.)*72., i=floor(t), j=mod(i+1.,72.); vec2 q=clamp(p,vec2(.5/48.,.5/45.),vec2(1.-.5/48.,1.-.5/45.)), n=vec2(12.,6.); vec4 w=mix(textureLod(wind,(vec2(mod(i,12.),floor(i/12.))+q)/n,0.),textureLod(wind,(vec2(mod(j,12.),floor(j/12.))+q)/n,0.),t-i);
  vec2 a=p-w.xy, b=p-w.zw; vec3 g=textureLod(dress,a,l).rgb, h=textureLod(hair,b,l).rgb; float ga=textureLod(cut,a,l).r, ha=textureLod(cut,b,l).g; if(min(b.x,b.y)<.003||max(b.x,b.y)>.997){ h=vec3(0.); ha=0.; } return vec4(g*g*(1.-ha)+h*h,1.-(1.-ga)*(1.-ha)); }
#endif
vec3 scene(vec2 uv,vec2 s){ vec3 c;
  vec2 foot=vec2(s.x-.512,(s.y-WL)/.155)*500.; float fd=length(foot), ring=0., l=log2(max(800.*fwidth(s.y)/.7478,1.)), glint=0., soft_=0., dy=max(HZ-s.y,0.); vec2 m=s;
  if(dy>0.){ float z=1./(dy+.018); vec2 w=vec2(s.x*z*.9,z*1.15); float a=soft(w*vec2(.9,2.)+vec2(time*.05,time*.34))-.5, b=soft(w*vec2(1.1,2.2)+vec2(9.,time*.42))-.5, e=soft(w*vec2(3.1,6.4)+vec2(-time*.11,time*.83))-.5;
#if !LEFT
    ring=sin(fd*.17-time*1.5)*exp(-fd/95.)*clamp(fd/14.,0.,1.);
#endif
    vec2 off=vec2(a*.040+e*.014,b*.17+e*.07)*smoothstep(0.,.5,dy); m=vec2(s.x+off.x-ring*.006,max(2.*HZ-s.y+off.y*(.25+dy)+ring*.010,HZ+.003)); soft_=.9+1.6*dy; glint=soft(w*vec2(2.2,9.)+vec2(0.,time*.9)); }
  c=above(uv+(m-s)*glide,m,soft_);
  if(dy>0.){ float fr=mix(.80,.20,smoothstep(0.,.56,dy)); c*=sqrt(fr)*vec3(1.,.99,.975)*(.90+.26*glint*smoothstep(0.,.2,dy)); c=sqrt(c*c*(1.+.55*ring)+pow(max(ring,0.),3.)*.30*vec3(1.,.92,.82)); }
#ifdef HAS_wind
  if(s.x>BOX.x-.02&&s.x<BOX.x+BOX.z+.02&&s.y<BOX.y+BOX.w){
    if(s.y<WL+.004){ float dd=WL-s.y, n=soft(vec2(s.x*9.+time*.1,dd*95.-time*1.1))-.5, n2=soft(vec2(s.x*17.,dd*210.-time*2.3))-.5; vec4 g=her((vec2(s.x+(n*1.35+n2*.16)*(.0035+dd*.085),2.*WL-s.y+n*.012)-BOX.xy)/BOX.zw,l); float f=exp(-dd*2.4)*.9; c=sqrt(c*c*(1.-g.a*f)+g.rgb*f*.5); }
    vec4 g=her((s-BOX.xy)/BOX.zw,l)*smoothstep(-.0035,.0005,s.y-WL); c=sqrt(c*c*(1.-g.a)+g.rgb); }
#endif
  // A breath of haze over the horizon, and a little dust that catches the light
  float dx=s.x-AT.x; c=over(c,vec3(1.,.95,.88)*(.05*exp(-abs(s.y-HZ)*16.)+.13*exp(-abs(s.y-HZ)*75.))/(1.+dx*dx*.4)*(.6+.8*soft(vec2(s.x*1.3-time*.06,time*.05)))); c=over(c,vec3(1.,.94,.86)*motes(s,vec2(.016,.005))*.42*smoothstep(.46,.60,length(s-AT)));
  c=mix(c,vec3(dot(c,vec3(.35,.5,.15))),.16); return clamp(c*(1.06+.10*c)-.008,0.,1.); }`;
window.SCENE = { drift: .35, glsl: IVORY, left: { glsl: IVORY } };
