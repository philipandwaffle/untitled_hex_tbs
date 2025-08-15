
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

fn hsl_to_rgb(hsl: vec3<f32>) -> vec3<f32>{
    let c = (1.0-abs((2.0*hsl.z)-1.0)) * hsl.y;
    let x = c * (1.0 - abs(((hsl.x/60.0) % 2.0) - 1.0));
    let m = hsl.z - (c/2.0);
    let delta = vec3<f32>(m,m,m);
    
    if (hsl.x < 60.0){
        return vec3<f32>(c, x, 0.0) + delta;
    }else if (hsl.x < 120.0){
        return vec3<f32>(x, c, 0.0) + delta;
    }else if (hsl.x < 180.0){
        return vec3<f32>(0.0, c, x) + delta;
    }else if (hsl.x < 240.0){
        return vec3<f32>(0.0, x, c) + delta;
    }else if (hsl.x < 300.0){
        return vec3<f32>(x, 0.0, c) + delta;
    }else {
        return vec3<f32>(c, 0.0, x) + delta;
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
        return vec4<f32>(hsl_to_rgb(color.xyz),1.0);
    }
    // return hsl_to_rgb(lerp(color,tint,intensity));
    return vec4<f32>(lerp(hsl_to_rgb(color.xyz),hsl_to_rgb(tint),intensity), 1.0);
}