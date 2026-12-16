// Noise, depth intersections and the kiln flame adapted from Rimewatch c46f860.
fn rh_hash(st: vec2f) -> f32 {
    var p = fract(vec3f(st.xyx) * vec3f(0.1031,0.1030,0.0973));
    p += dot(p,p.yzx+33.33);
    return fract((p.x+p.y)*p.z);
}
fn rh_noise(st: vec2f) -> f32 {
    let a=floor(st);
    let b=fract(st);
    let f=b*b*(3.0-2.0*b);
    return mix(mix(rh_hash(a),rh_hash(a+vec2f(1,0)),f.x),mix(rh_hash(a+vec2f(0,1)),rh_hash(a+1.0),f.x),f.y);
}
fn rh_fbm(q:vec2f)->f32{
    var t=q;
    var a=0.52;
    var h=0.0;
    for(var i=0;i<6;i++){
        h+=rh_noise(t)*a;
        t=mat2x2f(1.7,-1.23,1.23,1.7)*t+vec2f(4.3,1.9);
        a*=0.5;
    }
    return h;
}
fn rh_variation(p: vec2f) -> f32 {
    return 0.53*rh_noise(p)+0.29*rh_noise(p*2.83+9.22)+0.18*rh_noise(p*8.15);
}
fn rh_puddle(ray:vec3f,sun:vec3f,world:vec3f,t:f32,distance_camera:f32,src:vec3f,
        m:mat4x4f,size:vec2f,eye:vec3f)->vec3f {
    let wind=vec2f(0.42,0.11)*t;
    let a=world.xz*vec2f(0.91,2.4);
    let ripple=vec2f(rh_variation(a+wind),rh_variation(a*1.35-wind*1.25))-0.5;
    let n=normalize(vec3f(ripple.x*0.21,1.,ripple.y*0.19));
    let r=reflect(ray,n);
    let fres=pow(max(0.,1.+dot(ray,n)),3.6);
    let v=rh_variation(world.xz*0.12);
    var lake=mix(vec3f(0.005,0.066,0.081),vec3f(0.031,0.196,0.158),v);
    var reflection=vec3f(0.26,0.53,0.77);
    var dist=0.31;
    for(var i=0;i<16;i++){
        let delta=world+r*dist-eye;
        let z=dot(delta,m[3].xyz);
        let sample_uv=vec2f(0.5)+vec2f(dot(delta,m[0].xyz),-dot(delta,m[1].xyz))/(2.*z);
        if(z<0.05 || any(sample_uv<=vec2f(0.002)) || any(sample_uv>=vec2f(0.998))){break;}
        let pixel=vec2i(sample_uv*size);
        let actual=m[2].w/max(textureLoad(post_depth,pixel,0),0.00001);
        let drop=z-actual;
        if(drop>0.06 && drop<1.6+dist*0.24 && r.y*dist>0.065){
            let rec=textureLoad(post_colour,pixel,0).rgb;
            let border=min(sample_uv,1.-sample_uv);
            reflection=mix(reflection,rec,0.91*smoothstep(0.,0.08,min(border.x,border.y)));
            break;
        }
        dist=dist*1.34+0.31;
    }
    // The fall is drawn after opaque geometry. Reflect its two sheets at the
    // level of the basin, even when the lip leaves the screen.
    if(r.z< -.03 && r.y>0. && world.z> -31.){
        let plane=world+r*((-31.-world.z)/r.z);
        let x=plane.x+.23*(rh_noise(plane.xy*2.-t)-.5);
        let d=min(abs(x-3.)/2.2,abs(x-11.)/1.82);
        let height=smoothstep(-1.,1.,plane.y)*(1.-smoothstep(8.,11.1,plane.y));
        let silver=(1.-smoothstep(.32,1.36,d))*height;
        reflection+=vec3f(.28,.39,.45)*silver;
        let roof=world+r*((-38.-world.z)/r.z);
        let taper=abs(roof.x-7.)+.64*(roof.y-15.);
        let shadow=smoothstep(12.,16.,roof.y)*(1.-smoothstep(1.7,3.3,taper));
        reflection=mix(reflection,vec3f(.035,.12,.143),shadow*.48);
    }
    let sun_dot=max(dot(sun,r),0.);
    lake=mix(lake,reflection,0.25+0.69*fres);
    lake+=vec3f(1.,0.83,0.6)*(pow(sun_dot,350.)*0.49+pow(sun_dot,1850.)*4.4);
    return mix(lake,src,0.095+smoothstep(70.,170.,distance_camera)*0.20);
}
fn rh_flame(heat:f32)->vec3f{
    return vec3f(2.85,0.76*heat,0.12*heat*heat)*heat*heat;
}
// The same rising folds as the ring, sampled through a tapered volume.
// Reject the empty space before evaluating noise, then integrate only
// the part of the flame in front of the nearest opaque surface.
fn rh_torch(eye:vec3f,ray:vec3f,limit:f32,rim:vec4f,t:f32)->vec4f{
    let origin=(eye-rim.xyz)/rim.w;
    let offset=origin-vec3f(0.,0.46,0.);
    let mid= -dot(offset,ray);
    let nearest=offset+ray*mid;
    let det=0.46-dot(nearest,nearest);
    if(det<=0. || mid<=0. || mid>limit/rim.w+0.68){return vec4f(0.);}
    let distance=length(eye-rim.xyz);
    let fade=smoothstep(0.55,1.42,distance)*(1.-smoothstep(42.,60.,distance));
    if(fade<=0.){return vec4f(0.);}
    let start=max(0.,mid-sqrt(det));
    let end=min(limit/rim.w,mid+sqrt(det));
    if(end<=start){return vec4f(0.);}
    let phase=rim.x+rim.z;
    let flicker=0.92+0.09*sin(t*8.3+phase)+0.065*sin((t*8.3+phase)*2.7);
    // Keep the curl coherent through the flame. Anchor the noise to the
    // closest point on the ray so that depth edges cannot shift the pattern.
    let axis=nearest+vec3f(0.,0.46,0.);
    let uv=vec2f(phase+axis.x*5.7+axis.z*3.1,axis.y*2.7-t*3.15);
    let turbulence=rh_variation(uv*0.54)-0.5;
    let folds=rh_variation(uv+vec2f(turbulence*2.7,0.));
    let strands=rh_variation(vec2f(axis.z*7.-axis.x*4.+turbulence*2.,uv.y*1.25+phase));
    let crest=(folds-0.47)*1.7+(strands-0.47)*1.25;
    let step_len=(end-start)/8.;
    var glow=vec3f(0.);
    for(var i=0;i<8;i++){
        let pos=origin+ray*(start+(f32(i)+0.5)*step_len);
        let y=pos.y;
        if(y< -0.035 || y>1.08){continue;}
        let q=pos.xz-y*vec2f(0.14*y+turbulence*0.58,0.11*sin(phase+y*6.-t*3.));
        let r=length(q);
        let heat=clamp(1.44+crest*(0.92+y*0.27)-y*1.36/flicker-r*(3.45+y*0.55),0.,1.);
        let edge=(1.-smoothstep(0.24,0.34,r))*smoothstep(-0.035,0.01,y);
        glow+=rh_flame(heat)*edge*step_len*3.65*(1.-smoothstep(0.78,1.08,y));
    }
    // A bright sky or a sunlit leaf behind the core should not turn
    // the whole flame white. Let the thin edges transmit the background.
    let opacity=0.82*smoothstep(0.,1.05,glow.r);
    return vec4f(glow,opacity)*fade*smoothstep(0.,0.03,det);
}
// Intersect the view ray with bands of falling water. Each band widens
// and travels farther out from the lip as it descends. Opaque land,
// tracery and passing actors cut each stream at the scene depth.
fn rh_falls(src:vec3f,eye:vec3f,ray:vec3f,limit:f32,lip:vec3f,outward:vec3f,width:f32,drop:f32,t:f32)->vec3f{
    let right=cross(vec3f(0.,1.,0.),outward);
    let rel=eye-lip;
    let speed=4.2;
    var col=src;
    let slope=select(0.235,0.10,drop>26.);
    let normal=outward+vec3f(0.,slope,0.);
    let denom=dot(ray,normal);
    if(abs(denom)<0.001){return src;}
    for(var i=0;i<3;i++){
        let layer=f32(i)-1.;
        let dist=(0.32*layer-dot(rel,normal))/denom;
        if(dist<0. || dist>limit){continue;}
        let hit=rel+dist*ray;
        let h= -hit.y;
        let x=dot(hit,right);
        if(h< -0.07 || h>drop+1. || abs(x)>width*2.7){continue;}
        let age=max(h,0.)/drop;
        let travel=2.2*sqrt(max(h+0.28,0.))-speed*t;
        let wave=rh_noise(vec2f(x*1.7,travel*0.7)+layer);
        let tuft=rh_noise(vec2f(x*0.97+layer*0.18,travel*0.38));
        let crossflow=x/(width*(0.93-0.18*age))+(wave-0.5)*(0.13+0.4*age)+layer*0.23;
        let coord=vec2f(crossflow*width*4.,travel*1.6)+layer*27.5;
        let strands=rh_variation(coord);
        let rip=rh_noise(coord*vec2f(0.58,0.07));
        let mask=1.-smoothstep(0.56,1.05,abs(crossflow)+0.62*(rip-0.45));
        let foam=smoothstep(0.36,0.91,strands*0.72+rip*0.23+age*0.083+tuft*0.23);
        let broken=smoothstep(0.12,0.49,tuft+0.12*strands);
        let silver=vec3f(0.62,0.88,1.11)+vec3f(0.52,0.37,0.21)*smoothstep(0.36,0.77,rip);
        let glint=smoothstep(0.72,0.89,strands)*pow(max(0.,1.-abs(crossflow)),2.);
        let color=mix(vec3f(0.031,0.19,0.23),silver,foam)+vec3f(1.34,1.53,1.47)*glint;
        col=mix(col,color,mask*broken*(0.22+0.52*foam)*smoothstep(-0.06,0.19,h));
    }
    let base=lip+vec3f(0.,-drop,0.)+outward*slope*drop;
    let nearest=clamp(dot(base-eye,ray),0.,limit);
    let pos=eye+nearest*ray-base;
    if(dot(pos,pos)>width*width*14.){return col;}
    let noise=rh_variation(pos.xz*0.48+pos.y*0.25-vec2f(t*0.22,0.));
    let cloud=length(pos*vec3f(0.79,1.25,0.83))/width;
    let spray=1.-smoothstep(0.5,2.4,cloud+noise-0.55);
    let splinter=rh_noise(pos.xy*8.+pos.zy*5.-vec2f(t*0.61,t*3.1));
    let sparkle=smoothstep(0.9,0.989,splinter)*spray;
    var water=mix(col,vec3f(0.67,0.88,0.94),spray*(0.36+0.38*noise));
    if(ray.y< -0.02 && base.y<1.){
        let strike= (-0.98-eye.y)/ray.y;
        let r=length((eye+strike*ray-base).xz)/width;
        let radial=sin(23.*r-6.15*t+3.*noise);
        let veil=exp(-0.88*r)*(0.4+0.56*noise+0.42*radial*radial);
        if(strike>0. && abs(strike-limit)<0.42){
            water+=vec3f(0.28,0.72,0.81)*veil;
        }
    }
    return water+vec3f(0.53,0.64,0.62)*sparkle;
}
fn effect(colour:vec4f,depth:vec4f,size:vec2f,point:vec2f,p:array<vec4f,8>)->vec4f{
    let t=p[0].x;
    let m=transpose(exact_globals.view_proj);
    let forward=m[3].xyz;
    let dx=m[0].xyz/dot(m[0].xyz,m[0].xyz);
    let dy=m[1].xyz/dot(m[1].xyz,m[1].xyz);
    let eye= -m[0].w*dx-m[1].w*dy-m[3].w*forward;
    let ndc=(point-0.5)*vec2f(2.,-2.);
    let view_ray=forward+ndc.x*dx+ndc.y*dy;
    let ray=normalize(view_ray);
    let sun=normalize(vec3f(0.68,0.82,-0.56));
    let optical=m[2].w/max(depth.x,0.00001);
    let dist=optical*length(view_ray);
    let world=eye+view_ray*optical;
    var c=colour.rgb;
    if(depth.x>0.00001){
        let pool=world.xz-vec2f(7.,-48.35);
        if(eye.z< -17. && abs(world.y-12.322)<.006 && dot(pool,pool)<3.47){
            let radius=length(pool);
            let caustic=rh_variation(pool*5.+sin(pool.yx*6.+t*.73));
            let wave=sin(radius*34.-t*5.+caustic*6.);
            let foam=smoothstep(.72,1.,wave)*smoothstep(.41,.72,caustic);
            c=rh_puddle(ray,sun,world,t,optical,c,m,size,eye);
            c+=vec3f(.04,.67,.83)*(.35*caustic+.85*foam);
        }else if(abs(world.y-10.88)<.01 && abs(world.x-7.)<6.45 && world.z< -33. && world.z> -38.65){
            let rush=rh_variation(vec2f(world.x*3.,world.z*.94-t*2.68));
            let crest=smoothstep(-36.,-33.,world.z);
            c=mix(vec3f(.017,.19,.23),vec3f(.79,1.,1.16),smoothstep(.37,.86,rush+crest*.2));
        }else if(abs(world.y+0.98)<0.025 && ray.y<0.){
            if(p[0].y>0.){c=rh_puddle(ray,sun,world,t,optical,c,m,size,eye);}
            let d=min(length(world.xz-vec2f(3.,-30.)),length(world.xz-vec2f(11.,-30.)));
            let water=rh_variation(vec2f(d*1.6-t*1.7,world.x*.67));
            c+=vec3f(.64,.91,.89)*exp(-d*.34)*smoothstep(.19,.62,water);
        }else{
            let q=world.xy+world.z*vec2f(.65,.37);
            let detail=rh_variation(q*3.1);
            let scale=rh_variation(world.xz*.85+world.y*.31);
            c*=.62+.49*detail+.21*scale+.12*rh_noise(q*42.);
            if(world.z< -6. && world.x<27. && world.y>.03 && world.y<12.07){
                let fleck=rh_noise(world.xz*82.+world.y*42.);
                let joints=rh_variation(world.xz*8.+detail*1.76);
                let cracks=1.-smoothstep(.0,.034,abs(joints-.53));
                c*=.89+.26*fleck-.16*cracks;
            }
            if(abs(world.y)<.035){
                let uv=world.xz;
                let seams=rh_variation(uv*6.+4.*detail);
                let cracks=1.-smoothstep(.0,.032,abs(seams-.47));
                let dark=rh_noise(uv*63.);
                c*=.93+dark*.23-.21*cracks;
                let wet=smoothstep(.35,.68,rh_variation(uv*.81)+.4*seams-.11)*(1.-smoothstep(54.,60.,world.x));
                let r=reflect(ray,vec3f(0.,1.,0.));
                c=mix(c,c*.61+vec3f(.22,.31,.38)*pow(1.-abs(ray.y),2.2),wet);
                c+=vec3f(.12,.083,.045)*wet*pow(dark,5.);
                let drain=length(world.xz-vec2f(-2.,-1.));
                if(drain>3.45 && drain<3.86 && p[0].y>0.){
                    let wave=length(world.xz-p[1].xy)-p[1].z*.93;
                    let ripple=cos(wave*71.)*exp(-abs(wave)*13.)*(1.-smoothstep(.42,1.1,p[1].z));
                    let current=rh_variation(vec2f(32.*drain,world.x+world.z+1.6*t));
                    let glint=smoothstep(.42,.88,current+.32*ripple);
                    c=mix(c,vec3f(.025,.16,.152),.58)+vec3f(.68,.81,.82)*glint*.65;
                }
            }
            if(world.z< -28. && world.z> -39. && abs(world.x-7.)<10. && world.y<10.6 && world.y> -1.65){
                let flow=rh_fbm(vec2f(world.x*1.32+world.z*.7,world.y*.21));
                let moss=smoothstep(.4,.6,flow+detail*.24-.1);
                let bank=smoothstep(28.,31.,-world.z)*(1.-smoothstep(8.7,10.6,world.y))*(1.-smoothstep(8.,10.,abs(world.x-7.)));
                c=mix(c,mix(c,c*vec3f(.4,.77,.32),moss)*(.34+flow*.67),bank);
            }
        }
        let fog=1.-exp(-mix(.007,.00155,smoothstep(169.,230.,eye.x))*max(0.,dist-13.));
        if(world.x>58. && abs(world.y)<.075 && abs(world.z+1.)>.45){
            let grit=rh_variation(world.xz*1.64);
            let soot=rh_noise(world.xz*8.46+4.4*grit);
            c*=.47+.71*grit+.29*soot;
        }
        c=mix(c,vec3f(.49,.69,.79),fog*.61);
    }
    if(eye.x<95. && (ray.z< -.12 || eye.z < -24.) && p[0].w>0.){
        for(var i=0;i<2;i++){
            let x=3.+8.*f32(i);
            let lip=vec3f(x,10.88,-33.16);
            let width=select(2.24,1.75,i==1);
            c=rh_falls(c,eye,ray,dist,lip,vec3f(0.,0.,1.),width,11.86,t+f32(i)*2.87);
            c=rh_falls(c,eye,ray,dist,lip+vec3f(1.94,-.08,.18),vec3f(0.,0.,1.),.29,11.78,t+3.7);
        }
        let veil=eye+ray*clamp((-26.-eye.z)/select(.0001,ray.z,abs(ray.z)>.0001),0.,dist);
        let fade=smoothstep(19.,31.,dist)*exp(-.066*abs(veil.x-7.)-.63*abs(veil.y+1.6));
        c=mix(c,vec3f(.63,.91,.98),fade*(.34+rh_variation(veil.xy*.6-vec2f(t*.22,t*.09))));
    }
    if(eye.x<67. && eye.z< -25.){
        let near=1.-smoothstep(2.9,8.5,distance(p[7].xy,vec2f(7.,-48.35)));
        let core=vec3f(7.,12.93+1.16*near+.073*sin(t*2.1),-48.35)-eye;
        let d=length(core-ray*clamp(dot(core,ray),0.,dist));
        let wave=sin(t*3.-d*23.);
        c+=near*(vec3f(.14,.87,1.36)*exp(-3.7*d)*(.87+.13*wave)+vec3f(2.7,1.22,.19)*exp(-7.3*d));
    }
    if (p[0].z>0.){
    if(eye.x>139. && eye.x<210.) {
        for(var i=0;i<4;i++){
            let west=i>=2;
            let flame_origin=vec3f(select(183.7,171.8,west),1.24,-1.+select(5.8,7.6,west)*select(-1.,1.,i%2==1));
            let fire=rh_torch(eye,ray,dist,vec4f(flame_origin,1.37),t+f32(i)*3.76);
            c=c*(1.-fire.a)+fire.rgb;
        }
    }
    let rim=vec3f(-2.55,1.02,-3.35);
    let heat=rh_torch(eye,ray,dist,vec4f(rim,1.58),t);
    c=c*(1.-heat.a)+heat.rgb;
    let near=eye-rim+ray*clamp(dot(rim-eye,ray),0.,dist);
    if(near.y>0. && near.y<3.6 && length(near.xz)<1.9){
        let Smoke=rh_variation(vec2f(near.x*2.+near.z,near.y*1.5-t*.75));
        let swirl=near.xz-vec2f((.18+Smoke*.13)*near.y,.14*near.y);
        let haze=exp(-dot(swirl,swirl)*2.8)*smoothstep(.48,1.4,near.y)*(1.-smoothstep(1.45,3.55,near.y));
        c=mix(c,vec3f(.49,.42,.34),haze*Smoke*.46);
    }
    }
    if(eye.x>165.){
        let outside=smoothstep(165.,207.,eye.x);
        let sunward=max(0.,dot(ray,normalize(vec3f(.89,.41,-.24))));
        let alpine=smoothstep(387.,540.,eye.x);
        let sky=smoothstep(350.,670.,dist)*smoothstep(-.075,.135,ray.y);
        let layers=ray.xz/max(ray.y+.06,.05);
        let cloud=smoothstep(.48,.76,rh_variation(layers*vec2f(1.75,2.1)+vec2f(.012*t,0.)));
        let azure=mix(vec3f(.84,.72,.54),vec3f(.04,.275,.55),smoothstep(.0,.54,ray.y));
        let high=mix(azure,vec3f(1.34,1.27,1.04),cloud*.62);
        c=mix(c,high,sky*outside*.86);
        let haze=pow(sunward,9.)*smoothstep(8.,154.,dist);
        c+=outside*vec3f(1.,.73,.42)*(haze*.42+pow(sunward,800.)*sky*3.);
        let shadow=smoothstep(.13,.01+1.,1.-max(c.r,max(c.b,c.g)));
        c*=mix(vec3f(1.),mix(vec3f(1.03,1.,.95),vec3f(.75,.86,1.17),alpine),outside*shadow);
    }
    // Warm sky behind the high arches. Break the light with the high branches.
    let toward=max(0.,dot(ray,normalize(vec3f(-.062,.386,-1.))));
    let back=pow(toward,23.)*smoothstep(16.,65.,dist);
    c=mix(c,vec3f(1.59,1.04,.59),back*.51);
    if(ray.z< -.15){
        let s=clamp((-11.-eye.z)/ray.z,0.,dist);
        let sample_pos=eye+ray*s;
        let gate=smoothstep(5.,17.,dist)*exp(-abs(sample_pos.x-1.-.84*sample_pos.y)*.26)*smoothstep(-2.,4.,sample_pos.y);
        let streak=rh_variation(vec2f(.54*(sample_pos.x-.84*sample_pos.y)+.015*t,.018*t));
        c+=gate*smoothstep(.38,.79,streak)*vec3f(.134,.106,.066);
    }
    if(depth.x>0. && world.x>3.64 && world.x<5.12 && abs(world.z+3.38)<.17 && world.y>.46 && world.y<1.6){
        let drift=fract(t*1.13+world.x*4.+world.y*.9);
        let note=1.-smoothstep(.0,.13,abs(drift-.35));
        c+=vec3f(.49,.86,.92)*note*smoothstep(.04,.33,c.b-c.r);
    }
    // Follow the pulse along the inlaid bed. Caustics slide faster at the
    // middle of the run and break up at the bronze lips.
    let tide=p[6];
    if(tide.y>0. && abs(world.y)<.085 && world.x>3.9 && world.x<185.1 && world.z> -3.4){
        var bank=world.z+1.;
        var path_length=world.x;
        if(world.x<5.52){
            let v=world.xz-vec2f(5.52,-2.15);
            bank=length(v)-1.15;
            path_length=5.52-1.15*atan2(-v.x,v.y);
            if(v.y<0.){bank=4.37-world.x;path_length=3.714+v.y;}
        }
        let edge=bank;
        bank=abs(bank);
        let front=path_length-tide.x;
        if(bank<.4 && front>-.14){
            let path=path_length+t*(2.37-bank*2.1);
            let u=vec2f(path*1.63,edge*13.);
            let foam=rh_variation(u);
            let line=rh_noise(vec2f(.79*path,edge*23.+foam*2.4));
            let sky=vec3f(.33,.67,.67)*(1.-abs(ray.y));
            let glint=smoothstep(.48,.91,line)*smoothstep(.26,.64,foam);
            let boot=length(world.xz-p[1].xy)-p[1].z*.97;
            let ripple=cos(boot*86.)*exp(-abs(boot)*9.)*(1.-smoothstep(.42,.93,p[1].z));
            let surge=exp(-abs(front)*1.52)+smoothstep(.23,.36,bank)*foam;
            let shimmer=.5+.5*cos(edge*34.+foam*9.+line*5.);
            let flow=vec3f(.002,.104,.141)+sky*(.12+.32*foam)+vec3f(.46,.86,.92)*(glint*1.27+surge*.56+.14*ripple+.157*shimmer);
            c=mix(c,flow,smoothstep(-.13,.14,front+.18*line)*(1.-smoothstep(.293,.362,bank)));
        }
    }
    let h=p[2].xy;
    let facing=p[2].zw;
    let warn=p[3].x;
    let opening=p[3].z;
    let hit=p[3].w;
    if(abs(world.y-p[1].w)<.77 && (warn!=0. || opening>0. || hit>0.)){
        let r=world.xz-h;
        let along=dot(r,facing);
        let side=abs(dot(r,vec2f(facing.y,-facing.x)));
        let radius=length(r);
        if(warn!=0.){
            let rush=warn>0.;
            let extent=select(3.65,p[3].y+1.87,rush);
            let d=select(radius,side,rush);
            let gap=select(d-extent,max(side-1.22,along-extent),rush);
            let bounds=smoothstep(-.8,-.4,along)*(1.-smoothstep(.01,.12,gap));
            let pulse=fract(select(radius*.31,along*.39,rush)-t*1.83);
            let marks=exp(-abs(gap)*48.)+.53*exp(-abs(gap+.12)*76.);
            let heat=.056+.112*pulse+.23*pow(pulse,8.)+marks;
            let strength=smoothstep(.0,.21,abs(warn))*(.56+.64*abs(warn));
            c=c*(1.-bounds*.29)+bounds*strength*heat*vec3f(1.95,.365,.059);
        }
        let edge=radius-1.66;
        let wake=radius-4.3*(1.-hit);
        c+=vec3f(.098,.77,.99)*(opening*(exp(-abs(edge)*42.)+.3*exp(-abs(edge+.12)*55.))+hit*exp(-abs(wake)*18.));
    }
    // A filament is real geometry. The wider halo ends at scene depth.
    let power=p[4].w;
    if(power>.001){
        let a=p[4].xyz-eye;
        let ab=p[5].xyz-p[4].xyz;
        let side=ab-ray*dot(ray,ab);
        let u=clamp(-dot(side,a)/max(.0001,dot(side,side)),0.,1.);
        let v=a+u*ab;
        let delta=length(v-ray*clamp(dot(v,ray),0.,dist));
        let core=exp(-delta*6.)*(.25+.18*sin(16.*u-t*21.));
        let tear=length(a-ray*clamp(dot(a,ray),0.,dist));
        c+=vec3f(.12,.83,1.17)*power*(core+.89*exp(-tear*10.));
    }
    if(hit+opening>.001){
        let a=vec3f(h.x,p[1].w+1.41,h.y)-eye;
        let rel=ray*clamp(dot(ray,a),0.,dist)-a;
        let d=length(rel);
        let shimmer=.36+.35*sin(t*4.5+rel.y*8.);
        let arc=exp(-abs(d-.94)*7.)*(.14+.27*shimmer);
        let star=exp(-d*2.74)*(.68+2.5*exp(-abs(rel.y)*57.));
        c+=vec3f(.12,.75,1.07)*opening*arc+vec3f(1.71,1.45,.75)*hit*hit*star;
        if(opening>.75 && length(world.xz-h)<1.36 && world.y-p[1].w>.68 && world.y-p[1].w<2.2){
            let vein=rh_variation(world.xy*3.7+world.z*4.2);
            c+=vec3f(.19,1.14,1.48)*exp(-abs(vein-.46)*52.)*(.65+shimmer);
        }
    }
    if(eye.x<29.){
        let a=vec3f(4.37,1.33,-3.3)-eye;
        let v=ray*clamp(dot(ray,a),0.,dist)-a;
        let f=fract(t*.84);
        c+=vec3f(.23,.89,1.)*(.72*exp(-length(v)*2.8)+.39*exp(-abs(length(v)-f*1.4)*53.)*(1.-f));
    }
    if(p[7].w<23. && abs(world.y-tide.z)<.62){
        let r=length(world.xz-p[7].xy);
        c+=vec3f(.29,.64,.76)*exp(-abs(r-p[7].w*.049)*35.)*(1.-p[7].w/23.);
    }
    if(p[7].z>.001){
        let heart=vec3f(p[7].x,tide.z+.93,p[7].y)-eye;
        let delta=ray*clamp(dot(heart,ray),0.,dist)-heart;
        let heal=p[7].z;
        let angle=atan2(delta.x,delta.z+.001);
        let helix=sin(angle*3.+delta.y*5.+t*9.);
        let ring=exp(-27.*abs(length(delta.xz)-.96))*exp(-5.*abs(delta.y+1.-2.8*(1.-heal)));
        let veil=exp(-abs(length(delta)-1.04-helix*.12)*12.);
        c+=vec3f(.066,1.,.303)*heal*(veil*(.45+.32*helix)+ring);
    }
    c+=vec3f(.42,.046,.017)*smoothstep(41.,65.,tide.w)*smoothstep(.23,.64,length(point-.5));
    let shadow=1.-smoothstep(.07,.55,dot(c,vec3f(.22,.68,.10)));
    let adjusted=c*mix(vec3f(1.18,1.062,.98),vec3f(.78,.93,1.),shadow);
    return vec4f(max(adjusted-vec3f(.008,.01,.009),vec3f(.0)),colour.a);
}
