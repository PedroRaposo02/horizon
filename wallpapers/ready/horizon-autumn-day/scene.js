window.LOOK = {"season":2,"vista":false,"night":false};
(()=>{
const {season,vista,night}=window.LOOK;
const glsl=`
#define KIND ${season}
const bool outside=${vista}, dark=${night};
float box(vec2 p,vec4 rect){
 vec2 d=min(p-rect.xy,rect.zw-p);
 return smoothstep(0.,.008,min(d.x,d.y));}
float flakes(vec2 p,float rate,float density,float size,int kind){
 float r=0.;
 for(int i=0;i<2;i++){
 float a=float(i);
 vec2 grid=vec2(density*(1.+a*.48),density*.35*(1.+a*.48));
 if(kind==2)grid*=vec2(1.7,.28);
 float t=time*rate*(1.-a*.43);
 vec2 pos=(p-vec2(t*.06,t))*grid;
 if(kind!=2)pos.x+=.32*sin(p.y*6.+time*1.13+a*3.);
 vec2 cell=floor(pos),q=fract(pos)-.5;
 float h=hash(cell+7.*a);
 q-=(vec2(h,hash(cell+17.))-.5)*.49;
 float fade=1.-smoothstep(.15,.25,max(abs(q.x),abs(q.y)));
 q/=grid;
 float turn=time*2.7+h*25.;
 if(kind==0){q=rot(.29+sin(turn)*.48)*q;q.y*=.35+.91*abs(cos(turn*.71));}
 if(kind==2){q.x-=q.y*.06;q.y*=.012;}
 float z=size*(.55+.45*h)/(1.+.4*a);
 r+=fade*(1.-smoothstep(.25,1.,length(q)/z))*(.5+.5*h);
 }return min(1.,r);}
vec3 scene(vec2 uv,vec2 s){
 vec2 p=vec2((s.x+662.5/168.)*168./961.,.5-.5*s.y);
 float x=p.x,y=p.y;
 vec3 c=texture(pic,vec2(x,1.-y)).rgb;
 float wind=sin(time*W(.74)+x*9.-y*3.);
#if KIND == 0
 float zone=outside?1.-smoothstep(.64,.69,x):max(box(p,vec4(.051,.01,.205,.78)),box(p,vec4(.261,.02,.625,.78))*(1.-smoothstep(.568,.60,x+.30*y)));
 float petals=flakes(p,.085,6.,.0048,0)*zone*(1.-smoothstep(.68,.91,y));
 c=mix(c,dark?vec3(1.,.51,.59):vec3(1.,.79,.82),petals*.94);
 if(outside){
 float water=smoothstep(.70,.75,y-.14*x)*(1.-smoothstep(.52,.54,x));
 float v=soft(vec2(x*63.+time*.8,y*162.-time*2.3));
 c*=1.+water*(v-.5)*.62;
 c+=water*smoothstep(.79,.98,v)*vec3(.29,.19,.15);}
#else
#if KIND == 1
 float surf=outside?box(p,vec4(.12,.51,.74,.85))*(1.-smoothstep(.91,.97,y+x*.58)):box(p,vec4(.14,.44,.74,.66))*(1.-smoothstep(.85,.90,y+x*.43));
 float light=soft(vec2(118.*x+wind,336.*y-time*3.1));
 float gleam=smoothstep(.65,.94,light)*surf;
 c+=gleam*(dark?vec3(.18,.22,.33):vec3(.43,.45,.44));
 c*=1.+surf*.13*wind;
 if(dark&&outside)c+=vec3(.041,.084,.11)*motes(s,vec2(.004,.012));
#else
#if KIND == 2
 float zone=outside?1.-box(p,vec4(.73,-.1,.922,.94)):max(box(p,vec4(.13,.01,.38,.27)),box(p,vec4(.44,.01,.683,.27)));
 float rain=flakes(p,1.05,29.,.00068,2)*zone;
 c=mix(c,vec3(.78,.84,.91),rain*(dark?.22:.32));
 if(outside){float wet=smoothstep(.73,.96,y)*(1.-smoothstep(.64,.74,x));c*=1.+wet*.26*(soft(vec2(77.*x,y*137.+time*2.))-.5);}
#else
 float win=outside?max(box(p,vec4(.009,.17,.292,.78)),box(p,vec4(.316,.108,.557,.744))):max(box(p,vec4(.0,.0,.17,.66)),box(p,vec4(.21,.0,.544,.66))*(1.-smoothstep(.548,.56,x+y*.14)));
 c=mix(c,vec3(.91,.96,1.),win*flakes(p,.109,17.,.00183,1)*.84);
 vec2 steam=p-(outside?vec2(.692,.397):vec2(.732,.332));
 float h=-steam.y;
 steam.x+=h*.086+.008*sin(h*36.-time*1.7)*smoothstep(0.,.075,h);
 c+=vec3(1.,.93,.84)*.155*exp(-pow(abs(steam.x)/(.009+.05*abs(h)),2.))*smoothstep(0.,.045,h)*(1.-smoothstep(.05,.21,h))*(.65+.35*sin(h*63.-time*2.));
#endif
#endif
#endif
 float glint=soft(vec2(x*6.-time*.12,y*3.+time*.09));
 c*=1.+(glint-.5)*(dark?.081:.058);
 return c;
}`;
window.SCENE={drift:0,glsl,left:{glsl,share:['pic']}};
})();
