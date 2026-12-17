// A strip swept by the last six tip positions. Refract the scene behind it.
fn effect(colour:vec4f,depth:vec4f,size:vec2f,point:vec2f,p:array<vec4f,8>)->vec4f {
    let m=transpose(exact_globals.view_proj);
    let dx=m[0].xyz/dot(m[0].xyz,m[0].xyz);
    let dy=m[1].xyz/dot(m[1].xyz,m[1].xyz);
    let eye= -m[0].w*dx-m[1].w*dy-m[3].w*m[3].xyz;
    let ndc=(point-.5)*vec2f(2.,-2.);
    let ray=m[3].xyz+ndc.x*dx+ndc.y*dy;
    let limit=m[2].w/max(depth.x,.00001);
    let axis=normalize(ray);
    let age=p[0].w;
    let spin=smoothstep(1.,1.45,p[1].w);
    var c=colour.rgb;
    var wind=0.;
    var rim=0.;
    var offset=vec2f(0.);
    if(p[1].w>.001){
        for(var i=1;i<7;i++){
            let a=p[i].xyz-eye;
            let v=p[i+1].xyz-p[i].xyz;
            let tangent=v-axis*dot(v,axis);
            let u=clamp(-dot(a,tangent)/max(dot(tangent,tangent),.00001),0.,1.);
            let at=a+u*v;
            let z=dot(at,axis);
            if(z<0. || z>limit*length(ray)+.013){continue;}
            let delta=at-axis*z;
            let d=length(delta);
            let strength=mix(p[i].w,p[i+1].w,u);
            let flow=strength*(1.-smoothstep(.006,.125+.066*spin,d));
            if(flow>wind){
                wind=flow;
                offset=vec2f(dot(delta,m[0].xyz),-dot(delta,m[1].xyz))*(1.+.48*spin);
            }
            rim=max(rim,strength*(1.-smoothstep(.003,.026+.012*spin,d)));
        }
    }
    // A passing blade lifts a short fan of dust from the ground on its exit side.
    let hit=eye+ray*limit;
    let local=hit-p[0].xyz;
    let r=length(local.xz);
    let life=smoothstep(-1.,5.,age)*(1.-smoothstep(9.,22.,age));
    var dust=0.;
    if(life>.001 && abs(local.y)<.64 && r<3.6){
        let dir=normalize(p[5].xz-p[0].xz+vec2f(.0001));
        let facing=dot(dir,local.xz)/max(.01,r);
        let grain=sin(hit.x*16.+age*.21)*sin(hit.z*18.-age*.18);
        let roll=r-1.08-age*(.067+.036*spin)+.091*grain;
        let ground=(1.-smoothstep(.19,.62,abs(local.y)))*smoothstep(-.4-.54*spin,.84-.35*spin,facing);
        dust=ground*life*(1.-smoothstep(.01,.50+.16*spin,abs(roll)))*(.69+.31*grain)*(1.+.47*spin);
        offset+=dust*vec2f(.06*grain,.122);
    }
    if(wind+dust>.001){
        let src=clamp(vec2i(point*size+offset*size.y*.035),vec2i(0),vec2i(size)-1);
        let bent=textureLoad(post_colour,src,0).rgb;
        c=mix(c,bent,clamp(wind+.68*dust,0.,.88));
        c=mix(c,vec3f(.7,.74,.72),.115*wind+.23*rim);
        let glint=exp(-abs(age)*.35)*smoothstep(.54,1.22,rim);
        c+=vec3f(.41,.84,1.12)*glint;
        c=mix(c,vec3f(.42,.287,.145),dust*.33);
    }
    return vec4f(c,colour.a);
}
