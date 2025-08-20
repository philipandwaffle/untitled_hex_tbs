#import bevy_sprite::mesh2d_vertex_output::VertexOutput

struct StatBarMat {
    foreground_color: vec3<f32>,
    background_color: vec3<f32>,
    percent: f32,
};


@group(2) @binding(0) var<uniform> material: StatBarMat;

struct Vertex {
    @location(0) position: vec3<f32>,
    // and color at location 1
    @location(1) uv: vec2<f32>,
};

@fragment
fn fragment(vertex: VertexOutput) ->  @location(0) vec4<f32> {

    var color: vec4<f32>;

    if (vertex.uv.x < material.percent) {
        color = vec4<f32>(material.foreground_color,1.0);
    } else {
        color = vec4<f32>(material.background_color,1.0);
    }


    return color;
}