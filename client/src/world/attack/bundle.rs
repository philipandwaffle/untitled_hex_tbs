use bevy::{
    ecs::bundle::Bundle,
    math::{Quat, Vec2},
    render::mesh::Mesh2d,
    sprite::{ColorMaterial, MeshMaterial2d},
    transform::components::Transform,
};
use common::world::attack::post_effect::PostEffect;

use crate::consts::ATTACK_Z;

#[derive(Bundle)]
pub struct CommonAttackBundle {
    post_effect: PostEffect,
    trans: Transform,
    mesh: Mesh2d,
    mat: MeshMaterial2d<ColorMaterial>,
}
impl CommonAttackBundle {
    pub fn new(
        post_effect: PostEffect,
        pos: Vec2,
        z_rot: f32,
        mesh: Mesh2d,
        mat: MeshMaterial2d<ColorMaterial>,
    ) -> Self {
        return Self {
            post_effect,
            trans: Transform::from_translation(pos.extend(ATTACK_Z))
                .with_rotation(Quat::from_rotation_z(z_rot)),
            mesh,
            mat,
        };
    }
}
