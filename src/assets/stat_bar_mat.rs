use bevy::{
    asset::Asset,
    color::Hsla,
    reflect::TypePath,
    render::render_resource::{AsBindGroup, ShaderRef},
    sprite::Material2d,
};
const SHADER_ASSET_PATH: &str = "shaders/stat_bar.wgsl";
#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct StatBarMat {
    #[uniform(0)]
    cur: f32,
    max: f32,
}
impl StatBarMat {}

impl Material2d for StatBarMat {
    fn fragment_shader() -> ShaderRef {
        SHADER_ASSET_PATH.into()
    }
}
