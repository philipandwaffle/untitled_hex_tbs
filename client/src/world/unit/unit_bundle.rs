use bevy::{
    camera::visibility::Visibility,
    ecs::{bundle::Bundle, entity::Entity},
    math::{Vec2, vec3},
    render::mesh::Mesh2d,
    sprite_render::{ColorMaterial, MeshMaterial2d},
    transform::components::Transform,
};

use crate::{
    assets::handles::{Handles, MatKey, MeshKey},
    consts::{UNIT_SCALE, UNIT_Z},
    world::unit::component::UnitRoot,
};

#[derive(Bundle)]
pub struct UnitRootBundle {
    root: UnitRoot,
    trans: Transform,
    vis: Visibility,
}
impl UnitRootBundle {
    pub fn new(pos: Vec2, hp_bar: Entity, ap_bar: Entity, mv_bar: Entity) -> Self {
        return Self {
            root: UnitRoot::new(hp_bar, ap_bar, mv_bar),
            trans: Transform::from_translation(pos.extend(UNIT_Z)),
            vis: Visibility::Inherited,
        };
    }
}

#[derive(Bundle)]
pub struct UnitSpriteBundle {
    trans: Transform,
    vis: Visibility,
    mesh: Mesh2d,
    mat: MeshMaterial2d<ColorMaterial>,
}
impl UnitSpriteBundle {
    pub fn new(group_id: usize, handles: &Handles) -> Self {
        let mut mat_key = MatKey::Purple;
        if group_id == 1 {
            mat_key = MatKey::Blue;
        }
        return Self {
            trans: Transform::default().with_scale(vec3(UNIT_SCALE, UNIT_SCALE, 1.0)),
            vis: Visibility::Inherited,
            mesh: Mesh2d(handles.get_mesh(MeshKey::Circle)),
            mat: MeshMaterial2d(handles.get_mat(mat_key)),
        };
    }
}
