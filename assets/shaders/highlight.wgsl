
#import bevy_sprite::mesh2d_vertex_output::VertexOutput

// struct HighlightData {
//     // cur_color: vec4<f32>,
//     tint_color: vec4<f32>,
//     tint_intensity: f32,
// };


// @group(2) @binding(0) var<uniform> highlight_data: HighlightData;
// @group(2) @binding(0) var<storage, read> colors: array<f32, 4>;
@group(2) @binding(0) var<uniform> color: vec3<f32>;
@group(2) @binding(1) var<uniform> tint: vec3<f32>;
@group(2) @binding(2) var<uniform> intensity: f32;

fn hsv_to_rgb(hsv: vec3<f32>) -> vec4<f32>{
    let c = hsv.z * hsv.y;
    let x = c * (1.0 - abs(((hsv.x/60.0) % 2.0) - 1.0));
    let m = hsv.z - c;
    const a = 1.0;
    
    if (hsv.x < 60.0){
        return vec4<f32>(c, x, 0.0, a);
    }else if (hsv.x < 120.0){
        return vec4<f32>(x, c, 0.0, a);
    }else if (hsv.x < 180.0){
        return vec4<f32>(0.0, c, x, a);
    }else if (hsv.x < 240.0){
        return vec4<f32>(0.0, x, c, a);
    }else if (hsv.x < 300.0){
        return vec4<f32>(x, 0.0, c, a);
    }else {
        return vec4<f32>(c, 0.0, x, a);
    }
}


fn lerp(source: vec3<f32>, dest: vec3<f32>, intensity: f32) -> vec3<f32> {
    let x_diff = dest.x - source.x;
    let y_diff = dest.y - source.y;
    let z_diff = dest.z - source.z;
    return source + (vec3(x_diff,y_diff,z_diff) * intensity);
}

@fragment
fn fragment(    
) -> @location(0) vec4<f32> {
    if intensity == 0{
        return hsv_to_rgb(color);
    }
    return hsv_to_rgb(lerp(color,tint,intensity));
}