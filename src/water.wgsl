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
    let basin=world.x>760.;
    let chop=select(1.,.52-.31*smoothstep(8.,56.,distance_camera),basin);
    let n=normalize(vec3f(ripple.x*0.21*chop,1.,ripple.y*0.19*chop));
    let r=reflect(ray,n);
    let fres=pow(max(0.,1.+dot(ray,n)),3.6);
    let v=rh_variation(world.xz*0.12);
    var lake=mix(vec3f(0.005,0.066,0.081),vec3f(0.031,0.196,0.158),v);
    var reflection=vec3f(0.26,0.53,0.77);
    if(basin){reflection=vec3f(.13,.315,.32);}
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
            // Reject foreground silhouettes and soften the miss at the edge of a step.
            let confidence=select(.91,.78*(1.-smoothstep(.48,1.6+dist*.24,drop)),basin);
            reflection=mix(reflection,rec,confidence*smoothstep(0.,0.08,min(border.x,border.y)));
            break;
        }
        dist=dist*1.34+0.31;
    }
    // The fall is drawn after opaque geometry. Reflect its two sheets at the
    // level of the basin, even when the lip leaves the screen.
    if(world.x<81. && r.z< -.03 && r.y>0. && world.z> -31.){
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
