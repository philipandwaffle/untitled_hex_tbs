use bevy::{
    asset::Asset,
    math::Vec3,
    pbr::Material,
    reflect::TypePath,
    render::render_resource::{AsBindGroup, ShaderRef},
    sprite::Material2d,
};

const SHADER_ASSET_PATH: &str = "shaders/stat_bar.wgsl";

#[derive(Asset, AsBindGroup, TypePath, Debug, Clone)]
pub struct StatBarMat {
    #[uniform(0)]
    pub foreground_color: Vec3,
    #[uniform(0)]
    pub background_color: Vec3,
    #[uniform(0)]
    pub percent: f32,
}
impl StatBarMat {
    pub fn new(foreground_color: Vec3, background_color: Vec3, percent: f32) -> Self {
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
