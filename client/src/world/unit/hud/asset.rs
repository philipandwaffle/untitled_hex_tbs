use bevy::{
    asset::Asset,
    math::{Vec3, Vec4},
    reflect::TypePath,
    render::render_resource::AsBindGroup,
    shader::ShaderRef,
    sprite_render::Material2d,
};

const SHADER_ASSET_PATH: &str = "shaders/stat_bar.wgsl";

#[derive(Asset, AsBindGroup, TypePath, Debug, Clone)]
pub struct StatBarMat {
    #[uniform(0)]
    pub foreground_color: Vec4,
    #[uniform(0)]
    pub background_color: Vec4,
    #[uniform(0)]
    pub percent: f32,
}
impl StatBarMat {
    pub fn new(foreground_color: Vec4, background_color: Vec4, percent: f32) -> Self {
        return Self {
            foreground_color,
            background_color,
            percent,
        };
    }
}

impl Material2d for StatBarMat {
    fn fragment_shader() -> ShaderRef {
        SHADER_ASSET_PATH.into()
    }
}
