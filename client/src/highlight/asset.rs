use bevy::{
    asset::Asset, math::Vec3, reflect::TypePath, render::render_resource::AsBindGroup,
    shader::ShaderRef, sprite_render::Material2d,
};

const SHADER_ASSET_PATH: &str = "shaders/highlight.wgsl";

#[derive(Asset, TypePath, AsBindGroup, Debug, Clone)]
pub struct HighlightMat {
    #[uniform(0)]
    pub color: Vec3,
    #[uniform(1)]
    pub tint_color: Vec3,
    #[uniform(2)]
    pub intensity: f32,
}
impl HighlightMat {
    pub fn new(color: Vec3, tint_color: Vec3) -> Self {
        return Self {
            color,
            tint_color,
            intensity: 0.0,
        };
    }
}

impl Material2d for HighlightMat {
    fn fragment_shader() -> ShaderRef {
        SHADER_ASSET_PATH.into()
    }
}
