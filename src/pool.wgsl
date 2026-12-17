fn rh_surface(colour:vec4f,m:mat4x4f,size:vec2f,eye:vec3f,ray:vec3f,floor_d:f32,p:array<vec4f,8>)->vec4f {
    if(ray.y>=-.001){return colour;}
    let d=(p[1].x-eye.y)/ray.y;
    if(d<=0. || d>floor_d){return colour;}
    let hit=eye+ray*d;
    let uv=(hit.xz-p[0].xy)/p[0].zw;
    if(dot(uv,uv)>1.48){return colour;}
    let t=p[1].y;
    let water_depth=(d-floor_d)*ray.y;
    let depth_mix=smoothstep(.008,.225,water_depth);
    let fine=rh_variation(hit.xz*4.12);
    var rings=0.;
    var spray=0.;
    for(var i=2;i<8;i++){
        let step=p[i];
        let age=step.z;
        let r=distance(hit.xz,step.xy);
        let v=r-(.065+age*(1.71-.41*age))*step.w;
        let life=step.w*(1.-smoothstep(.19,1.19,age));
        rings+=life*cos(61.*v)*exp(-abs(v)*12.);
        let crown=abs(v+.04+.066*(fine-.5));
        let froth=smoothstep(.23,.72,fine)*exp(-age*3.8);
        spray+=life*froth*(1.54*exp(-crown*9.)+.52*exp(-r*1.6));
    }
    let delta=hit.xz-rh_impact.xz;
    if(p[1].z>0. && dot(delta,delta)<25.){
        // The splash footprint follows the width of the stone weir.
        let shore=length(vec2f(delta.x,max(0.,abs(delta.y)-rh_sill*.74)));
        let churn=rh_variation(delta*2.6+vec2f(.94,-.44)*t+fine);
        let front=shore+.62*(churn-.5)+.22*(fine-.5);
        let wake=exp(-.91*shore)*(1.-smoothstep(3.,4.,shore));
        let wave=cos(14.*front-11.*t);
        rings+=wake*wave*.46;
        spray+=wake*(.12+1.3*churn)*(1.-smoothstep(.23,1.21,front));
        spray+=wake*smoothstep(.68,.99,wave)*(.14+.46*churn);
    }
    let sun=normalize(vec3f(.68,.82,-.56));
    let water=rh_puddle(normalize(ray),sun,hit+vec3f(0.,.042,.029)*rings,t,d,colour.rgb,m,size,eye);
    let fres=pow(1.-abs(normalize(ray).y),3.);
    let pebbles=colour.rgb*vec3f(.44,.67,.59)*(.79+.51*fine);
    let surface=mix(pebbles,water,.19+.52*depth_mix+.25*fres);
    let crest=vec3f(.52,.67,.69)*(.38*rings+.94*spray);
    let fade=smoothstep(.001,.036,water_depth)*(1.-smoothstep(50.,67.,d));
    return vec4f(mix(colour.rgb,max(surface+crest,vec3f(0.)),fade),colour.a);
}

// Integrate only the wet part of the central arch. A volume keeps its
// profile when the rider turns to look along the sill or back up the road.
fn rh_spill(src:vec3f,eye:vec3f,ray:vec3f,limit:f32,t:f32)->vec3f{
    let inv=1./select(ray,vec3f(.00001),abs(ray)<vec3f(.00001));
    let a=(rh_impact-vec3f(1.45,.05,2.7)-eye)*inv;
    let b=(rh_lip+vec3f(.28,.11,2.7)-eye)*inv;
    let lo=min(a,b);
    let hi=max(a,b);
    let start=max(0.,max(lo.x,max(lo.y,lo.z)));
    let end=min(limit,min(hi.x,min(hi.y,hi.z)));
    if(start>=end){return src;}

    // Distance from the lip grows linearly in flight time. The same
    // parcels of water stretch vertically under gravity as they descend.
    let drop=rh_lip.y-rh_impact.y;
    let flight=sqrt(drop/4.905);
    let step_len=(end-start)/16.;
    var col=src;
    for(var i=0;i<16;i++){
        let at=eye+ray*(end-(f32(i)+.5)*step_len);
        let h=rh_lip.y-at.y;
        let age=sqrt(max(h,0.)/drop);
        let center=mix(rh_lip.x,rh_impact.x,age);
        let x=at.x-center;
        let z=at.z-rh_lip.z;
        let spread=age*age;
        let radius=.21+.44*spread;
        if(abs(x)>radius*1.45 || abs(z)>rh_sill+.92*spread){continue;}
        let flow=age*flight-t;
        let curl=rh_noise(vec2f(2.9*z+.7*x,flow*7.4));
        let offset=(curl-.5)*(.09+.79*spread);
        let crossflow=z+offset;
        let side=abs(crossflow)/(rh_sill*(1.-.24*age+.41*spread));
        let sheet=abs(x-offset*.85)/radius;
        let edge=1.-smoothstep(.72,1.08,side);
        let mass=edge*(1.-smoothstep(.18,1.1,sheet));
        let streak=vec2f(crossflow*11.7+x*3.,flow*14.);
        let threads=mix(rh_noise(streak),rh_noise(streak*vec2f(3.1,1.52)),.29);
        let split=rh_noise(vec2f(z*3.1+offset,flow*2.7));
        let foam=smoothstep(.39,.75,threads*.87+split*.17+.05*spread);
        let broken=smoothstep(.23,.66,split*.67+threads*.33-.12*spread);
        let density=mass*mix(6.6,1.04,age)*(.43+foam)*mix(1.,broken,smoothstep(.02,.6,age));
        let light=mix(vec3f(.046,.18,.22),vec3f(.75,.91,.94),foam);
        let glint=smoothstep(.69,.94,threads)*(.33+.67*curl);
        col=mix(col,light+vec3f(.57,.55,.49)*glint,1.-exp(-density*step_len));
    }

    // Wind tears the spray away from the pool, behind any passing rider.
    let foot=rh_impact+vec3f(-.19,.26,0.);
    let p=eye+ray*clamp(dot(foot-eye,ray),0.,limit)-foot;
    if(dot(p,p)<8.){
        let billow=rh_variation(p.xz*1.45+p.y*1.72-vec2f(-t*.61,t*.39));
        let cloud=length(p*vec3f(.82,1.24,.54));
        let base=1.-smoothstep(.17,1.41,cloud+1.23*(billow-.48));
        let spray=rh_noise(p.xy*15.+p.zy*8.-vec2f(-t*1.7,t*7.7));
        col=mix(col,vec3f(.72,.86,.88),base*(.76-.4*billow));
        col+=vec3f(.66,.83,.88)*smoothstep(.71,.96,spray)*base;
    }
    let range=distance(eye,rh_impact);
    let haze=smoothstep(46.,148.,range);
    return mix(src,col,(1.-.53*haze)*(1.-smoothstep(122.,173.,range)));
}

fn effect(colour:vec4f,depth:vec4f,size:vec2f,point:vec2f,p:array<vec4f,8>)->vec4f {
    let m=transpose(exact_globals.view_proj);
    let dx=m[0].xyz/dot(m[0].xyz,m[0].xyz);
    let dy=m[1].xyz/dot(m[1].xyz,m[1].xyz);
    let eye= -m[0].w*dx-m[1].w*dy-m[3].w*m[3].xyz;
    let ndc=(point-0.5)*vec2f(2.,-2.);
    let ray=m[3].xyz+ndc.x*dx+ndc.y*dy;
    let floor_d=m[2].w/max(depth.x,.00001);
    var c=colour;
    if(p[1].w>0. && depth.x>=.00001){
        c=rh_surface(c,m,size,eye,ray,floor_d,p);
    }
    if(p[1].z>0.){
        c=vec4f(rh_spill(c.rgb,eye,normalize(ray),floor_d*length(ray),p[1].y),c.a);
    }
    return c;
}
