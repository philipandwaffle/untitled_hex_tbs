use bevy::{
    camera::visibility::Visibility,
    ecs::bundle::Bundle,
    math::{IVec3, Quat, vec3},
    render::mesh::Mesh2d,
    sprite_render::{ColorMaterial, MeshMaterial2d},
    transform::components::Transform,
};
use common::world::hex_map::hex_space::HexSpace;

use crate::{
    actions::visuals::component::Line,
    assets::handles::{Handles, MatKey, MeshKey},
    consts::LINE_Z,
};

#[derive(Bundle)]
pub struct LineBundle {
    line: Line,
    trans: Transform,
    vis: Visibility,
    mesh: Mesh2d,
    mat: MeshMaterial2d<ColorMaterial>,
}
impl LineBundle {
    pub fn new(
        handles: &Handles,
        hex_space: &HexSpace,
        mat_key: MatKey,
        thickness: f32,
        from: IVec3,
        to: IVec3,
    ) -> Self {
        let from = hex_space.ihex_to_pixel(from);
        let to = hex_space.ihex_to_pixel(to);
        let dir = to - from;
        let dist = dir.length();
        let z_rot = dir.y.atan2(dir.x);
        return Self {
            line: Line,
            trans: Transform::from_translation(from.midpoint(to).extend(LINE_Z))
                .with_rotation(Quat::from_rotation_z(z_rot))
                .with_scale(vec3(dist, thickness, 1.0)),
            vis: Visibility::Inherited,
            mesh: Mesh2d(handles.get_mesh(MeshKey::Rectangle)),
            mat: MeshMaterial2d(handles.get_mat(mat_key)),
        };
    }
}
