use std::f32::consts::PI;

use bevy::{
    asset::Assets,
    color::{Hue, Luminance, Saturation},
    ecs::{bundle::Bundle, component::Component, entity::Entity, system::Commands},
    math::{IVec3, Quat, Vec2, Vec3, ivec3, vec3},
    render::{mesh::Mesh2d, view::Visibility},
    sprite::MeshMaterial2d,
    transform::components::Transform,
};

use crate::{
    assets::handles::{Handles, MatKey, MeshKey},
    consts::{HEX_SCALE, HEX_Z},
    highlight::asset::HighlightMat,
    spawnable::Spawnable,
    world::{
        effect::Effect,
        hex_map::hex::{component::HexMarker, env::r#type::EnvType, hex::Hex},
    },
};

#[derive(Bundle)]
pub struct HexBundle {
    marker: HexMarker,
    trans: Transform,
    vis: Visibility,
    mesh: Mesh2d,
    mat: MeshMaterial2d<HighlightMat>,
}
impl HexBundle {
    pub fn new(
        handles: &Handles,
        mats: &mut Assets<HighlightMat>,
        hex: &Hex,
        hex_pos: IVec3,
        pixel_pos: Vec2,
    ) -> Self {
        let color = match hex.env_type {
            EnvType::None => handles.colors[&MatKey::Black],
            EnvType::Grass => handles.colors[&MatKey::Green],
            EnvType::Water => handles.colors[&MatKey::SkyBlue],
        };
        let color = vec3(color.hue(), color.saturation(), color.luminance());

        return Self {
            marker: HexMarker::new(hex_pos),
            trans: Transform::from_translation(pixel_pos.extend(HEX_Z))
                .with_rotation(Quat::from_rotation_z(PI / 6.0))
                .with_scale(vec3(HEX_SCALE, HEX_SCALE, 1.0)),
            vis: Visibility::Inherited,
            mesh: Mesh2d(handles.get_mesh(MeshKey::Hex)),
            mat: MeshMaterial2d(mats.add(HighlightMat::new(color, vec3(0.5, 0.5, 0.5)))),
        };
    }
}
impl Spawnable<()> for HexBundle {
    fn spawn(self, commands: &mut Commands, _: ()) -> Entity {
        return commands.spawn(self).id();
    }
}
