// The Veil uses Rimewatch's forward spherical cap. Depth clips the near
// and far faces separately so the traveller can stand inside the rim.
const aqua = vec3f(.045,1.26,1.81);
const lapis = vec3f(.024,.27,1.);
const amber = vec3f(2.6,1.43,.365);

fn hash2(uv:vec2f)->f32{
    var p=fract(uv.xyx*vec3f(.1031,.103,.0973));
    p+=dot(p,p.yzx+33.33);
    return fract((p.x+p.y)*p.z);
}
fn grain(uv:vec2f)->f32{
    let b=floor(uv);
    let f=fract(uv);
    let a=f*f*(3.-2.*f);
    return mix(mix(hash2(b),hash2(b+vec2f(1,0)),a.x),mix(hash2(b+vec2f(0,1)),hash2(b+1.),a.x),a.y);
}
fn veins(p:vec2f)->f32{
    return grain(p)*.57+grain(p*2.96+4.3)*.29+grain(p*8.6)*.14;
}
fn line(d:f32,width:f32)->f32{
    return exp(-abs(d)*width);
}
// Strings are painted in the shield's own tangent plane. A travelling
// displacement reaches the shorter strings last. Both ends stay at the rim.
fn harp(disk:vec2f, surge:f32, t:f32, film:f32)->vec3f{
    let index=clamp(round(disk.x*5.),-4.,4.);
    let foot=index*.2;
    let half_span=sqrt(max(.01,.81-foot*foot));
    let y=disk.y/half_span;
    let knot=1.-smoothstep(.88,1.,abs(y));
    let age=max(0.,(1.-surge)*.417-abs(foot)*.14);
    let wave=sin(age*(91.+17.*abs(index)))*exp(-age*9.)*surge;
    let dx=disk.x-foot-cos(y*1.571)*(.073*wave+.009*sin(t*3.+index));
    let drop=fract((disk.y+t*(.24+.023*index))*2.2+index*.372-.16*wave)-.5;
    let bead=exp(-1900.*dx*dx-91.*drop*drop);
    let wire=line(dx,155.)*(.36+film*.32+1.52*abs(wave));
    return knot*(mix(aqua,amber,.48+.41*surge)*wire+vec3f(.7,1.,1.)*bead*(.62+surge));
}
fn veil(eye:vec3f,ray:vec3f,limit:f32,origin:vec3f,axis:vec3f,r:f32,surge:f32,t:f32)->vec3f{
    let side=vec3f(-axis.z,0.,axis.x);
    let w=smoothstep(0.,1.4,r);
    let v=eye-origin;
    let b=dot(v,ray);
    let det=b*b-dot(v,v)+r*r;
    var glow=vec3f(0.);
    if(det<=0.){return glow;}
    for(var i=0;i<2;i++){
        let d=-b+select(-1.,1.,i==1)*sqrt(det);
        let n=(v+ray*d)/r;
        let z=dot(axis,n);
        if(d>0. && d<limit && z>.28){
            let disk=vec2f(dot(side,n),n.y);
            let u=length(disk);
            let a=atan2(disk.y,disk.x+.00001);
            let spin=a+2.35*u-t*1.83;
            let flow=vec2f(cos(spin),sin(spin))*u;
            let curl=veins(flow*4.8-t*.23)-.5;
            let film=veins(flow*9.6+curl*2.7+t*.37);
            let thread=sin(6.*a+19.*u+curl*4.+t*5.);
            let stream=line(thread,10.)*film*smoothstep(.1,.7,u);
            let edge=z-.43+curl*.13;
            let rim=line(edge,13.)+2.8*line(edge,105.);
            let wave=u-(1.-surge)*1.62+curl*.08;
            let ripple=surge*(line(wave,24.)+.41*line(wave+.125,54.));
            // Gold leaves run in opposite directions around the lip.
            let leaf=.074*sin(8.*a+t*1.56);
            let inlay=line(abs(z-.62)-abs(leaf),143.)+.55*line(z-.515,163.);
            let facet=.12*line(u-.38-.19*cos(5.*a-.73*t),68.);
            let fresnel=pow(1.-min(1.,abs(dot(n,ray))),3.);
            let fade=smoothstep(.28,.39,z)*smoothstep(0.,.062,limit-d)*smoothstep(0.,.075,det);
            let radiance=harp(disk,surge,t,film)+lapis*(.035+film*film*.52+stream*.66+fresnel*.39)
                +aqua*(rim*(.36+film)+ripple+stream*.54+facet+.3*fresnel)
                +amber*inlay*(.27+film);
            glow+=radiance*fade*(.73+.51*surge)*w;
        }
    }
    return glow;
}

// Flaring sheets of water. Intersect both sides of each spiral
// and let the scene's depth mask the far side where it crosses the actor.
fn spring(eye:vec3f,ray:vec3f,limit:f32,centre:vec2f,life:f32,t:f32,release:f32)->vec3f{
    let v=eye-vec3f(centre.x,0.,centre.y);
    let age=1.-life;
    let height=(1.-exp(-12.*age))*(4.4+release*2.3);
    let gain=smoothstep(0.,.62,life)*smoothstep(0.,.12,age);
    let aa=max(.00001,dot(ray.xz,ray.xz));
    let b=dot(ray.xz,v.xz);
    let cc=dot(v.xz,v.xz);
    var glow=vec3f(0.);
    for(var i=0;i<2;i++){
        let k=f32(i);
        let slope=.106+.125*k;
        let rad=(.34+.42*k+age*(.44+.18*k))*(1.+.16*release)+slope*v.y;
        let width=aa-slope*slope*ray.y*ray.y;
        let along=b-rad*slope*ray.y;
        let det=along*along-width*(cc-rad*rad);
        if(det<=0. || abs(width)<.00001){continue;}
        for(var j=0;j<2;j++){
            let d=(-along+select(-1.,1.,j==1)*sqrt(det))/width;
            let p=v+d*ray;
            if(d<=0. || d>limit || p.y<0. || p.y>height){continue;}
            let a=atan2(p.x,p.z+.00001);
            let f=p.y/height;
            let flow=a+(.68-k*1.67)*p.y-t*(2.15-4.1*k);
            let swirl=vec2f(cos(flow),sin(flow));
            let m=veins(swirl*3.1+(p.y-t*5.2)*.86);
            let spray=grain(swirl*31.+vec2f(.8,.3)*(p.y*4.-t*19.));
            let strand=sin(flow*3.+m*1.5);
            let crest=.69+.19*cos(flow*4.+p.y*1.8)+.22*(m-.5);
            let mask=(1.-smoothstep(crest-.22,crest+.16,f))*smoothstep(0.,.13,limit-d);
            let lace=.8*line(strand,15.)+.27*line(strand-.26,21.);
            let foam=line(crest-f,86.)*(.25+spray)*smoothstep(.38,.75,m);
            let breakup=smoothstep(.22,.62,m+.27*spray-.31*f+.07*sin(p.y*8.-t*9.));
            let wash=lapis*(m*m*.54+.042+spray*.13)+aqua*(lace+foam+.49*line(strand,3.)*m);
            let wisps=line(sin(flow*9.+m*4.+p.y),9.)*smoothstep(.59,.87,spray);
            let seam=amber*line(strand+.38,42.)*smoothstep(.36,.73,m);
            let fade=smoothstep(.0,.24+.12*m,det);
            let front=select(1.,.66,j==0);
            glow+=gain*mask*(breakup*(wash+seam)+wisps*aqua)*(.71+.51*k)*fade*front;
        }
    }
    let d=clamp(-b/aa,0.,limit);
    let axis=v+ray*d;
    let r=length(axis.xz);
    let flare=mix(aqua,amber,release);
    glow+=gain*flare*(.82*line(r,5.)+1.94*line(r,45.))*(1.-smoothstep(.42*height,height,axis.y));
    let floor_pos=v+ray*limit;
    if(abs(floor_pos.y)<.085){
        let u=length(floor_pos.xz);
        let a=atan2(floor_pos.z,floor_pos.x+.0001);
        let petals=abs(cos(4.*a-t*.56));
        let pulse=4.8*(1.-exp(-3.2*age));
        let wave=line(u-pulse,26.)+.55*line(u-pulse+.21,39.);
        let filigree=line(u-1.6-.42*petals,55.)+.72*line(u-2.13,78.);
        glow+=gain*(aqua*(wave*1.68+.54*line(u-pulse,4.))+amber*filigree*smoothstep(1.4,2.,pulse));
    }
    return glow;
}

// Distance to the visible portion of a short segment of the baked tip arc.
fn fissure(x:f32,seed:f32)->f32{
    let b=floor(x);
    return mix(hash2(vec2f(b,seed)),hash2(vec2f(b+1.,seed)),fract(x))-.5;
}
fn fork(x:f32,seed:f32)->f32{
    return fissure(x,seed)+.43*fissure(x*3.6,seed+7.)+.18*fissure(x*12.7,seed+3.)
        +.077*fissure(x*34.,seed+9.);
}

// The current starts at the animated palm. The two outer strands sweep
// into the centre as the water reaches the shell.
fn conduit(eye:vec3f,ray:vec3f,limit:f32,hand:vec3f,end:vec3f,u:f32,t:f32)->vec3f{
    let a=hand-eye;
    let ab=end-hand;
    let axis=normalize(ab+vec3f(.00001));
    let side=normalize(cross(axis,vec3f(0.,1.,.00001)));
    let up=cross(side,axis);
    let ortho=ab-ray*dot(ray,ab);
    let f=clamp(-dot(ortho,a)/max(.0001,dot(ortho,ortho)),0.,u);
    let p=a+ab*f;
    let d=clamp(dot(p,ray),0.,limit);
    let v=d*ray-p;
    let dist=length(v);
    let ball=length(a-ray*clamp(dot(a,ray),0.,limit));
    if(min(dist,ball)>1.35){return vec3f(0.);}
    let w=smoothstep(.01,.63,u);
    let theta=f*13.4-t*28.;
    let bend=sin(3.14159*f)*(1.-.6*u);
    let polar=side*cos(theta)+up*sin(theta);
    let kink=side*fork(f*7.,floor(t*14.))*bend*.32;
    let r=length(v-kink);
    let outer=min(length(v-.48*bend*polar),length(v+.48*bend*polar));
    let flare=pow(u,3.);
    let coil=length(v-.23*bend*polar.yzx);
    let pool=line(ball-.12-.13*u,44.)+line(ball,4.)+3.*line(ball,15.);
    return w*(aqua*(pool+.78*line(r,7.)+1.58*line(outer,62.))
        +vec3f(1.7,3.8,5.2)*line(r,37.)*(.44+flare)
        +amber*(line(coil,62.)+.17*pool));
}

// The three channels meet at chest height. Measure each against the scene
// depth so limbs, columns and the foreground bank occlude the discharge.
fn skyfall(eye:vec3f,ray:vec3f,limit:f32,centre:vec3f,age:f32,gold:f32)->vec3f{
    let v=centre-eye;
    let side=normalize(vec3f(-v.z,0.,v.x)+vec3f(.0001,0.,0.));
    let ahead=cross(side,vec3f(0.,1.,0.));
    let dist=dot(v.xz,ray.xz)/max(.0001,dot(ray.xz,ray.xz));
    let local=dist*ray-v;
    if(local.y< -1.5 || dist<0. || length(local.xz)>5.){return vec3f(0.);}
    let height=local.y;
    let energy=exp(-5.3*age)+.56*line(age-.145,33.);
    let fork_time=floor(age*12.);
    let seed=5.+fork_time*11.;
    let color=mix(vec3f(.09,.64,2.4),vec3f(2.2,.73,.11),gold);
    var glow=vec3f(0.);
    for(var i=0;i<3;i++){
        let k=f32(i);
        let signum=select(-1.,1.,i==1);
        let split=select(0.,signum,i>0);
        let y=height+select(0.,.39,i==2);
        let x=fork(y*1.82,seed+2.*k)*.58*min(1.,abs(y)*1.8);
        let span=split*(.74+.63*abs(y))*(1.-exp(-abs(y)*1.9));
        let z=.28*fissure(y*3.,seed+4.+k);
        let p=v+side*(x+span)+ahead*z+vec3f(0.,height,0.);
        let r=length(ray*clamp(dot(p,ray),0.,limit)-p);
        let width=select(1.,.38,i>0);
        let trail=line(r,19./width);
        let spark=line(r,76./width);
        glow+=width*(color*(1.9*trail+line(r,4.7))+vec3f(7.,8.,8.)*spark);
    }
    return glow*energy*(1.-smoothstep(.32,.54,age));
}

// A ragged, fast front followed by a much slower crest and a dark trough.
// The water and spray ride cylinders in world space, not a screen overlay.
fn breaker(eye:vec3f,ray:vec3f,limit:f32,at:vec2f,age:f32)->vec3f{
    let v=eye-vec3f(at.x,0.,at.y);
    let aa=max(.00001,dot(ray.xz,ray.xz));
    let b=dot(ray.xz,v.xz);
    let speed=1.-exp(-4.3*age);
    let rad=.38+speed*4.15;
    let det=b*b-aa*(dot(v.xz,v.xz)-rad*rad);
    let tint=aqua;
    var foam=vec3f(0.);
    let envelope=smoothstep(0.,.048,age)*(1.-smoothstep(.18,.93,age));
    if(det>0.){
        for(var i=0;i<2;i++){
            let d=(-b+select(-1.,1.,i==1)*sqrt(det))/aa;
            let p=v+ray*d;
            if(d<=0. || d>limit || p.y<0. || p.y>2.65){continue;}
            let n=p.xz/rad;
            let curl=veins(n*9.+vec2f(.3,-.56)*(p.y*2.-age*7.));
            let brush=grain(n*82.+p.y*2.7-age*4.);
            let angle=atan2(n.x,n.y+.00001);
            let crests=pow(.5+.5*cos(angle*15.+11.*curl),4.);
            let height=(.12+curl*.52+crests*.83)*(.35+brush)*envelope;
            let y=p.y-height;
            let spray=line(y,24.)*(.24+brush*brush*1.5);
            let water=(1.-smoothstep(-.25,.04,y))*(.19+curl*.29+brush*.46);
            let fragment=step(.73,brush)*line(y-.32*curl,34.);
            let fade=smoothstep(0.,.12,limit-d)*smoothstep(0.,.6,det);
            foam+=fade*(tint*(spray+fragment)+lapis*water)*select(.62,1.,i==1);
        }
    }
    let floor_pos=v+ray*limit;
    if(abs(floor_pos.y)<.13){
        let p=floor_pos.xz;
        let r=length(p);
        let n=p/max(.001,r);
        let phase=atan2(n.x,n.y+.00001);
        let shock=r-rad+(.07*sin(phase*11.)+.12*fissure(phase*19.,1.));
        let wake=line(shock,11.)+1.26*line(shock+.17,43.)+.54*line(shock+.42,19.);
        let stream=phase*8.+1.2*fork(r*4.,5.)+sin(phase*13.);
        let cracks=line(sin(stream),29.)+line(sin(stream*.5+r),15.)*.32;
        let scale=smoothstep(.2,.82,r)*(1.-smoothstep(rad-.8,rad+.1,r));
        foam+=tint*(wake+cracks*scale*1.77)+lapis*.59*line(shock+.26,3.);
    }
    return foam*envelope;
}

// Sunburst. Two fronts lift off the same ground, the inner one shedding
// embers through the gaps in the faster outer flame. Composite far to near.
fn wildfire(col:vec3f,eye:vec3f,ray:vec3f,limit:f32,at:vec2f,age:f32)->vec3f{
    let v=eye-vec3f(at.x,0.,at.y);
    let aa=max(.00001,dot(ray.xz,ray.xz));
    let b=dot(ray.xz,v.xz);
    let speed=1.-exp(-4.3*age);
    let life=smoothstep(0.,.052,age)*(1.-smoothstep(.26,.91,age));
    let rise=age*3.6;
    var c=col;
    for(var i=0;i<4;i++){
        let inner=f32(select(0,1,i==1 || i==2));
        let rad=.38+speed*(5.29-.58*inner);
        let det=b*b-aa*(dot(v.xz,v.xz)-rad*rad);
        if(det<=0.){continue;}
        let d=(-b+select(1.,-1.,i>=2)*sqrt(det))/aa;
        let p=v+ray*d;
        if(d<=0. || d>=limit || p.y < -.12 || p.y>3.){continue;}
        // The advancing edge passes between the lens and the player.
        let foreground=1.-smoothstep(3.2,6.8,d);
        let visibility=smoothstep(.72,3.8,d)*select(1.,.68,i>=2)
            *(1.-.83*foreground*smoothstep(.24,1.31,p.y));
        let fade=smoothstep(0.,.26,limit-d)*smoothstep(0.,.52,det)*life*visibility;
        let n=p.xz/rad;
        let y=p.y+.08;
        let a=atan2(n.x,n.y+.00001);
        let lift=y-rise*(1.+.38*inner);
        let turbulence=veins(n*9.+vec2f(1.7,-.82)*lift+inner*13.);
        let lean=y*(turbulence-.38);
        let uv=n*33.+vec2f(n.y,-n.x)*(3.6*lean+inner*7.3);
        let tongues=veins(uv+vec2f(.7,1.9)*lift);
        let hot=(turbulence*.84+tongues*1.16-.58)*1.46-y*(.46+.33*inner)/max(.29,life);
        let body=smoothstep(-.095,.24,hot);
        let flame=mix(vec3f(1.29,.032,.003),vec3f(3.21,.43,.018),smoothstep(.02,.53,hot));
        let core=mix(flame,vec3f(4.5,2.38,.48),smoothstep(.49,1.25,hot));
        let haze=vec3f(.49,.068,.005)*smoothstep(-.42,.22,hot);
        let ember=vec2f(a*62.+lean*1.12,lift*4.3);
        let speck=fract(ember)-.5;
        let seed=hash2(floor(ember));
        let sparks=smoothstep(.88,.96,seed)*line(length(speck*vec2f(1.,.72)),10.);
        let glow=vec3f(6.,1.83,.18)*sparks*(1.-smoothstep(.94,2.9,y));
        c=c*(1.-.84*fade*body)+fade*(core*body+haze+glow);
    }
    let floor_pos=v+ray*limit;
    if(abs(floor_pos.y)<.46){
        let r=length(floor_pos.xz);
        let coal=veins(floor_pos.xz*4.1);
        let edge=r-.38-5.29*speed+coal*.59;
        c+=vec3f(2.4,.39,.031)*life*line(floor_pos.y,6.)*line(edge,2.1)*(.36+coal);
    }
    return c;
}

// Integrate only the visible stretch of a plume. The bottom spreads as the
// body buckles, then the upper curls rise and shear into the prevailing wind.
fn smoulder(col:vec3f,eye:vec3f,ray:vec3f,limit:f32,base:vec3f,u:f32,ward:vec4f,heading:f32)->vec3f{
    let rise=smoothstep(.15,1.,u);
    let axis=vec2f(sin(heading),-cos(heading));
    let side=vec2f(-axis.y,axis.x);
    let delta_xz=base.xz-ward.xy;
    let shove=smoothstep(.15,1.4,ward.z)*(1.-smoothstep(2.,5.,length(delta_xz)))
        *smoothstep(-.8,1.,dot(delta_xz,axis));
    let drift=side*select(-1.,1.,dot(delta_xz,side)>0.)*shove*(.83+.48*rise);
    let centre=base+vec3f(.76*rise+drift.x,1.24+1.23*rise+.58*shove,.42*rise+drift.y);
    let delta=centre-eye;
    let along=dot(ray,delta);
    let r=2.14+rise;
    let span=r*r-dot(delta,delta)+along*along;
    if(span<=0. || along< -r || along>limit+r){return col;}
    let near=max(0.,along-sqrt(span));
    let stride=(min(limit,along+sqrt(span))-near)/10.;
    if(stride<=0.){return col;}
    var density=0.;
    let seed=base.x*.63+base.z*4.3;
    let width=.29+.58*smoothstep(0.,.26,u)+.51*rise;
    for(var j=0;j<10;j++){
        let local=eye+ray*(near+(f32(j)+.5)*stride)-centre;
        let y=local.y;
        let w=local.xz-vec2f(.21,.10)*y-.21*vec2f(sin(seed+y*3.-u*8.),cos(seed*.76+y*2.-u*9.));
        let shell=1.-length(vec3f(w/width,y/(1.73+.67*rise)));
        if(shell>-.24){
            let swirl=vec2f(w.x+.51*w.y,y-2.7*u)+seed;
            let f=veins(swirl*2.4+1.1*grain(swirl*1.25+u*1.9)+w.y*.91);
            let soot=smoothstep(.015,.39,shell+(f-.53)*1.48-.32*rise);
            density+=soot*stride*smoothstep(.02,.4,y+1.24+1.23*rise);
        }
    }
    let mass=density*smoothstep(.0,.19,u)*(1.-smoothstep(.26,.9,u))*(1.-.86*shove);
    let hue=mix(vec3f(.046,.048,.052),vec3f(.004,.003,.006),smoothstep(.04,.67,mass));
    return mix(col,hue,1.-exp(-mass*2.52));
}

fn effect(colour:vec4f,depth:vec4f,size:vec2f,point:vec2f,p:array<vec4f,8>)->vec4f{
    if(p[0].z==0. && p[1].z==0. && p[2].z==0. && p[4].w==0.){return colour;}
    let m=transpose(exact_globals.view_proj);
    let dx=m[0].xyz/dot(m[0].xyz,m[0].xyz);
    let dy=m[1].xyz/dot(m[1].xyz,m[1].xyz);
    let eye= -m[0].w*dx-m[1].w*dy-m[3].w*m[3].xyz;
    let ndc=(point-.5)*vec2f(2.,-2.);
    let v=m[3].xyz+ndc.x*dx+ndc.y*dy;
    let ray=normalize(v);
    let limit=m[2].w/max(depth.x,.00001)*length(v);
    var c=colour.rgb;
    let t=p[1].w;
    let h=p[2].xy;
    let charge=p[2].z;
    let spell=p[1].z;
    let centre=vec3f(h.x,1.42+p[1].y,h.y);
    let warm=p[2].w>2.5;
    let sky_eye=eye-vec3f(0.,p[1].y,0.);
    let room=eye+ray*limit-centre;
    let around=length(room);
    let pulse=spell;
    let prime=charge;
    // Let the shadow move out from the contact and leave the actors legible.
    let shade=smoothstep(1.1,4.7,around);
    let gather=max(.73*prime,.56*smoothstep(.42,.98,pulse));
    let shadow=select(vec3f(.20,.32,.49),vec3f(.46,.26,.18),warm);
    c*=mix(vec3f(1.),shadow,shade*gather);
    if(charge>.001){
        let arc=conduit(eye,ray,limit,p[3].xyz,centre,charge,t);
        c+=select(arc,arc.bgr*vec3f(1.38,.54,.22),warm);
    }
    if(prime>.001 && abs(room.y+1.42)<.12 && around<6.){
        let r=length(room.xz);
        let a=atan2(room.x,room.z+.00001);
        let radius=.49+3.12*(1.-prime);
        let leaves=abs(sin(a*6.+t*1.7));
        let ring=line(r-radius,51.)+.45*line(r-radius+.24,85.);
        let petals=line(r-radius*(.85+.22*leaves),48.);
        c+=select(aqua,amber,warm)*prime*(ring*1.83+petals+.5*line(r-radius,6.));
    }
    if(pulse>.001){
        let age=1.-pulse;
        let burst=centre-eye;
        let v0=ray*clamp(dot(burst,ray),0.,limit)-burst;
        let d0=length(v0);
        var fringe=0.;
        if(around<10.){fringe=veins(room.xz*1.64+room.y)*.14;}
        let front=around-.2-5.8*(1.-exp(-4.4*age))+fringe;
        let tint=select(vec3f(.16,1.05,2.75),vec3f(3.1,.68,.065),warm);
        let flash=exp(-age*18.);
        let key=line(d0,3.8)*4.+line(d0,1.56)*line(v0.y,34.)*5.25;
        c*=1.-.54*pulse*line(front+.59,1.46);
        c+=tint*(flash*key+pulse*pulse*line(front,7.)*.96);
        if(spell>.001){
            if(warm){
                if(around<11.){
                    let a=atan2(room.x,room.z+.001);
                    let r=length(room.xz);
                    let flare=pow(abs(cos(a*8.+age*3.)),23.);
                    let crest=5.9*(1.-exp(-5.*age));
                    let heat=line(r-crest+.27*sin(a*7.+t),6.)*line(room.y+1.12,1.1);
                    let coals=pow(max(0.,sin(a*39.+r*5.+room.y+age*7.)),18.)*line(r-crest,2.);
                    c+=vec3f(2.84,.64,.078)*pulse*(2.*heat+coals+flash*(.42+flare)*line(d0,.46));
                }
                // Shimmer only behind the flame front. Do not bend the silhouette
                // of a hand or blade crossing in front of it.
                let radius=.38+5.29*(1.-exp(-4.3*age));
                let into=dot(burst.xz,ray.xz)/max(.001,dot(ray.xz,ray.xz));
                let far=into+sqrt(max(0.,radius*radius-dot(burst.xz-ray.xz*into,burst.xz-ray.xz*into)));
                let vapour=eye+ray*far-centre;
                if(far>0. && limit>far+.6 && abs(vapour.y-.44)<1.32 && length(vapour.xz)<radius+.05){
                    let gust=veins(vapour.xz*2.7+vapour.y*.6-t*2.)-.5;
                    let shift=vec2f(gust,.54*gust)*size.y*.009*pulse;
                    let src=clamp(vec2i(point*size+shift),vec2i(0),vec2i(size)-1);
                    let strength=(1.-smoothstep(.32,1.32,abs(vapour.y-.44)))*smoothstep(0.,.09,age);
                    c=mix(c,textureLoad(post_colour,src,0).rgb,.57*strength*pulse);
                }
                c=wildfire(c,sky_eye,ray,limit,h,age);
            }else{
                c+=breaker(sky_eye,ray,limit,h,age);
                if(age<.54){c+=skyfall(eye,ray,limit,centre,age,0.);}
            }
        }
    }
    if(p[0].z>.001){
        let axis=vec3f(sin(p[3].w),0.,-cos(p[3].w));
        let origin=vec3f(p[0].x,1.16+p[1].x,p[0].y);
        c+=veil(eye,ray,limit,origin,axis,p[0].z,p[0].w,t);
    }
    if(spell>.001 && !warm){
        c+=spring(sky_eye,ray,limit,h,spell,t,0.);
    }
    for(var i=4;i<8;i++){
        if(p[i].w>0. && p[i].w<1.){
            c=smoulder(c,eye,ray,limit,p[i].xyz,p[i].w,p[0],p[3].w);
        }
    }
    return vec4f(c,colour.a);
}
