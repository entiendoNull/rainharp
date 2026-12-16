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
            let radiance=lapis*(.08+film*film*1.6+stream+fresnel*.87)
                +aqua*(rim*(.36+film)+ripple+stream*.75+facet+.53*fresnel)
                +amber*inlay*(.27+film);
            glow+=radiance*fade*(.84+surge)*w;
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
fn streak(a:vec3f,b:vec3f,ray:vec3f,limit:f32)->f32{
    let ab=b-a;
    let side=ab-ray*dot(ray,ab);
    let u=clamp(-dot(side,a)/max(.00001,dot(side,side)),0.,1.);
    let p=a+u*ab;
    return length(p-ray*clamp(dot(p,ray),0.,limit));
}

fn effect(colour:vec4f,depth:vec4f,size:vec2f,point:vec2f,p:array<vec4f,8>)->vec4f{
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
    if(p[0].z>.001){
        let dir=h-p[0].xy;
        let axis=vec3f(dir.x,0.,dir.y)/max(.001,length(dir));
        let origin=vec3f(p[0].x,1.16,p[0].y);
        c+=veil(eye,ray,limit,origin,axis,p[0].z,p[0].w,t);
    }
    if(p[1].z>.001){
        c+=spring(eye,ray,limit,p[1].xy,p[1].z,t,0.);
    }
    if(p[2].z>.001){
        let life=p[2].z;
        let age=1.-life;
        let burst=vec3f(h.x,1.42,h.y)-eye;
        let r=length(burst-ray*clamp(dot(burst,ray),0.,limit));
        let front=r-.18-3.85*(1.-exp(-5.*age));
        c+=mix(aqua,amber,.72)*life*life*(.56*line(front,5.)+.96*line(front,53.));
        if(p[2].w>.5){c+=spring(eye,ray,limit,h,life,t,1.)*.82;}
    }
    if(p[3].w>.001){
        let a=p[3].xyz-eye;
        let b=p[4].xyz-eye;
        let d=p[5].xyz-eye;
        let e=p[6].xyz-eye;
        let f=p[7].xyz-eye;
        let r=min(min(streak(a,b,ray,limit),streak(b,d,ray,limit)+.015),
                  min(streak(d,e,ray,limit)+.043,streak(e,f,ray,limit)+.072));
        c+=p[3].w*(aqua*.73*line(r,9.)+amber*2.13*line(r,53.)+lapis*.38*line(r,3.8));
    }
    return vec4f(c,colour.a);
}
