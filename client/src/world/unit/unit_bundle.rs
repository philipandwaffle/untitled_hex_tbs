use bevy::{
    ecs::{bundle::Bundle, entity::Entity},
    math::{Vec2, vec3},
    render::{mesh::Mesh2d, view::Visibility},
    sprite::{ColorMaterial, MeshMaterial2d},
    transform::components::Transform,
};

use crate::{
    assets::handles::{Handles, MatKey, MeshKey},
    consts::{UNIT_SCALE, UNIT_Z},
    world::unit::component::UnitMarker,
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
        group_id: usize,
        pos: Vec2,
        hp_bar: Entity,
        ap_bar: Entity,
        mv_bar: Entity,
        handles: &Handles,
    ) -> Self {
        let mut mat_key = MatKey::Purple;
        if group_id == 1 {
            mat_key = MatKey::Blue;
        }
        return Self {
            unit_marker: UnitMarker::new(hp_bar, ap_bar, mv_bar),
            trans: Transform::from_translation(pos.extend(UNIT_Z))
                .with_scale(vec3(UNIT_SCALE, UNIT_SCALE, 1.0)),
            vis: Visibility::Inherited,
            mesh: Mesh2d(handles.get_mesh(MeshKey::Circle)),
            mat: MeshMaterial2d(handles.get_mat(mat_key)),
        };
    }
}
