use bevy::{
    ecs::{bundle::Bundle, component::Component, entity::Entity, system::Commands},
    math::{Vec2, vec3},
    render::{mesh::Mesh2d, view::Visibility},
    sprite::{ColorMaterial, MeshMaterial2d},
    transform::components::Transform,
};

use crate::{
    assets::handles::{Handles, MatKey, MeshKey},
    consts::{UNIT_SCALE, UNIT_Z},
    spawnable::Spawnable,
    world::{
        hex_map::hex_space::HexSpace,
        unit::{component::UnitMarker, unit::Unit},
    },
};

#[derive(Bundle)]
pub struct UnitBundle {
    unit_marker: UnitMarker,
    trans: Transform,
    vis: Visibility,
    mesh: Mesh2d,
    mat: MeshMaterial2d<ColorMaterial>,
}
impl UnitBundle {
    pub fn new(
        pos: Vec2,
        hp_bar: Entity,
        ap_bar: Entity,
        mv_bar: Entity,
        handles: &Handles,
    ) -> Self {
        return Self {
            unit_marker: UnitMarker::new(hp_bar, ap_bar, mv_bar),
            trans: Transform::from_translation(pos.extend(UNIT_Z))
                .with_scale(vec3(UNIT_SCALE, UNIT_SCALE, 1.0)),
            vis: Visibility::Inherited,
            mesh: Mesh2d(handles.get_mesh(MeshKey::Circle)),
            mat: MeshMaterial2d(handles.get_mat(MatKey::Purple)),
        };
    }
}
