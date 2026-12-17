fn effect(colour:vec4f,depth:vec4f,size:vec2f,point:vec2f,p:array<vec4f,8>)->vec4f {
    let m=transpose(exact_globals.view_proj);
    let dx=m[0].xyz/dot(m[0].xyz,m[0].xyz);
    let dy=m[1].xyz/dot(m[1].xyz,m[1].xyz);
    let eye= -m[0].w*dx-m[1].w*dy-m[3].w*m[3].xyz;
    let ndc=(point-0.5)*vec2f(2.,-2.);
    let ray=m[3].xyz+ndc.x*dx+ndc.y*dy;
    if(ray.y>=-.001 || depth.x<.00001){return colour;}
    let d=(p[1].x-eye.y)/ray.y;
    let floor_d=m[2].w/depth.x;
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
    let sun=normalize(vec3f(.68,.82,-.56));
    let water=rh_puddle(normalize(ray),sun,hit+vec3f(0.,.042,.029)*rings,t,d,colour.rgb,m,size,eye);
    let fres=pow(1.-abs(normalize(ray).y),3.);
    let pebbles=colour.rgb*vec3f(.44,.67,.59)*(.79+.51*fine);
    var surface=mix(pebbles,water,.19+.52*depth_mix+.25*fres);
    if(p[0].x>800.){
        let caustic=rh_variation(hit.xz*1.72+sin(hit.zx*3.1+t*.67));
        let jade=vec3f(.003,.101,.092)*(.25+.86*caustic);
        let shade=smoothstep(.03,.34,colour.g+colour.b);
        let shimmer=rh_variation(hit.xz*vec2f(3.2,1.56)+vec2f(.14,-.27)*t);
        let streak=pow(max(0.,dot(normalize(ray.xz),normalize(vec2f(.91,.34)))),62.)*smoothstep(.45,.83,shimmer)*.42;
        let reflection=water*vec3f(.69,.86,.75)*(.55+shade*.64)+streak*vec3f(.67,.319,.094);
        surface=mix(pebbles,reflection+jade*(.71-.38*fres),.16+.42*depth_mix+.31*fres);
    }
    let crest=vec3f(.52,.67,.69)*(.38*rings+.94*spray);
    let fade=smoothstep(.001,.036,water_depth)*(1.-smoothstep(50.,67.,d*select(1.,.27,p[0].x>800.)));
    return vec4f(mix(colour.rgb,max(surface+crest,vec3f(0.)),fade),colour.a);
}
