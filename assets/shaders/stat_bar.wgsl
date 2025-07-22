#import bevy_pbr::forward_io::VertexOutput

@group(1) @binding(0) var<uniform> cur: f32;
@group(1) @binding(1) var<uniform> max: f32;

// Information passed from the vertex shader to the fragment shader.
struct VertexOutput {
    // The clip-space position of the vertex.
    @builtin(position) clip_position: vec4<f32>,
    // The color of the vertex.
    @location(0) color: vec3<f32>,
};

fn hsv_to_rgb(h: f32, s: f32, v: f32) -> vec4<f32>{
    let c = v * s;
    let x = c * (1.0 - abs(((h/60.0) % 2.0) - 1.0));
    let m = v - c;
    const a = 1.0;
    
    if (h < 60.0){
        return vec4<f32>(c, x, 0.0, a);
    }else if (h < 120.0){
        return vec4<f32>(x, c, 0.0, a);
    }else if (h < 180.0){
        return vec4<f32>(0.0, c, x, a);
    }else if (h < 240.0){
        return vec4<f32>(0.0, x, c, a);
    }else if (h < 300.0){
        return vec4<f32>(x, 0.0, c, a);
    }else {
        return vec4<f32>(c, 0.0, x, a);
    }
}


@fragment
fn fragment(
    mesh: VertexOutput,
) -> @location(0) vec4<f32> {
    return hsv_to_rgb(material.)
}