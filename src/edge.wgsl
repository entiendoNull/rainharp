// A small edge filter after tone mapping for tracery and gold thread.
fn rh_luma(c:vec3f)->f32{return dot(c,vec3f(.22,.69,.09));}
fn effect(colour:vec4f,depth:vec4f,size:vec2f,point:vec2f,p:array<vec4f,8>)->vec4f{
    let px=vec2i(point*size);
    let hi=vec2i(size)-1;
    let u=textureLoad(post_colour,max(px-vec2i(0,1),vec2i(0)),0).rgb;
    let d=textureLoad(post_colour,min(px+vec2i(0,1),hi),0).rgb;
    let l=textureLoad(post_colour,max(px-vec2i(1,0),vec2i(0)),0).rgb;
    let r=textureLoad(post_colour,min(px+vec2i(1,0),hi),0).rgb;
    let x=abs(rh_luma(r-l));
    let y=abs(rh_luma(d-u));
    let avg=.25*(u+d+l+r);
    let edge=max(max(x,y),2.1*abs(rh_luma(colour.rgb-avg)));
    let weight=smoothstep(.04,.31,edge)*p[0].x;
    let result=mix(colour.rgb,avg,weight*(.45+.7*min(x,y)/max(x+y,.001)));
    return vec4f(result,colour.a);
}
