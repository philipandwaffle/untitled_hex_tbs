use std::f32::consts::PI;

use bevy::{
    asset::Assets,
    camera::visibility::Visibility,
    color::{Hue, Luminance, Saturation},
    ecs::{bundle::Bundle, entity::Entity, system::Commands},
    math::{Quat, vec3},
    render::mesh::Mesh2d,
    sprite_render::MeshMaterial2d,
    transform::components::Transform,
};
use common::world::hex_map::hex::env::r#type::EnvType;

use crate::{
    assets::handles::{Handles, MatKey, MeshKey},
    consts::{ENV_Z, HEX_ENV_SCALE},
    highlight::asset::HighlightMat,
    spawnable::Spawnable,
    world::hex_map::hex::env::component::EnvMarker,
};

#[derive(Bundle)]
pub struct EnvBundle {
    marker: EnvMarker,
    trans: Transform,
    vis: Visibility,
    mesh: Mesh2d,
    mat: MeshMaterial2d<HighlightMat>,
}
impl EnvBundle {
    pub fn new(handles: &Handles, mats: &mut Assets<HighlightMat>, env_type: &EnvType) -> Self {
        let color = match env_type {
            EnvType::None => handles.colors[&MatKey::Black],
            EnvType::Grass => handles.colors[&MatKey::Green],
            EnvType::Water => handles.colors[&MatKey::SkyBlue],
        };
        let color = vec3(color.hue(), color.saturation(), color.luminance());

        return Self {
            marker: EnvMarker,
            trans: Transform::default()
                .with_translation(vec3(0.0, 0.0, ENV_Z))
                .with_rotation(Quat::from_rotation_z(PI / 6.0))
                .with_scale(vec3(HEX_ENV_SCALE, HEX_ENV_SCALE, 1.0)),
            vis: Visibility::Inherited,
            mesh: Mesh2d(handles.get_mesh(MeshKey::Hex)),
            mat: MeshMaterial2d(mats.add(HighlightMat::new(color, vec3(0.5, 0.5, 0.5)))),
        };
    }
}
impl Spawnable<()> for EnvBundle {
    fn spawn(self, commands: &mut Commands, _: ()) -> Entity {
        return commands.spawn(self).id();
    }
}
