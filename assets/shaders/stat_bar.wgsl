#import bevy_pbr::forward_io::VertexOutput
#import bevy_pbr::forward_io::FragmentOutput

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
fn fragment(vertex: Vertex) -> FragmentOutput {

    var out: FragmentOutput;

    if (vertex.uv.x < -0.0) {
    // if (mesh.uv.x <= material.percent) {
        out.color = vec4<f32>(material.foreground_color,1.0);
    } else {
        out.color = vec4<f32>(material.background_color,1.0);
    }

    out.color = vec4<f32>(vertex.uv.y,vertex.uv.x,0.0,1.0);

    return out;
}