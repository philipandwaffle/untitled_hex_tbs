use std::f32::consts::PI;

use crate::{
    consts::ATTACK_Z,
    spawnable::Spawnable,
    state_machine::world_sm::component::{Moving, Rotating},
};
use bevy::{
    asset::Assets,
    ecs::{bundle::Bundle, component::Component, entity::Entity, system::Commands},
    math::{
        Quat, Vec2,
        primitives::{Circle, Rectangle, Triangle2d},
        vec2, vec3,
    },
    render::mesh::{Mesh, Mesh2d},
    sprite::{ColorMaterial, MeshMaterial2d},
    transform::components::Transform,
};
use common::world::attack::visual_type::VisualType;

impl Spawnable<(Vec2, Vec2, &mut Assets<Mesh>, &mut Assets<ColorMaterial>)> for VisualType {
    fn spawn(
        self,
        commands: &mut Commands,
        (from, to, mesh, mat): (Vec2, Vec2, &mut Assets<Mesh>, &mut Assets<ColorMaterial>),
    ) -> Entity
    where
        Self: Sized,
    {
        let dir = to - from;
        let z_rot = dir.y.atan2(dir.x);

        match self {
            VisualType::Melee { color } => {
                let arc = PI * 0.1;
                let z_rot_from = z_rot - arc;
                let z_rot_to = z_rot + arc;

                let mesh = mesh
                    .add(Triangle2d::new(
                        vec2(0.0, 0.0),
                        vec2(2.0, -0.2),
                        vec2(2.0, 0.2),
                    ))
                    .into();
                let mat = mat.add(color);
                return commands
                    .spawn((
                        CommonAttackBundle::new(from, z_rot_from, mesh, MeshMaterial2d(mat)),
                        Rotating::new(PI * 2.0, z_rot_from, z_rot_to),
                    ))
                    .id();
            }
            VisualType::Circle { color, speed, r } => {
                let mesh = mesh.add(Circle::new(r)).into();
                let mat = mat.add(color);
                return commands
                    .spawn((
                        CommonAttackBundle::new(from, z_rot, mesh, MeshMaterial2d(mat)),
                        Moving::new(speed, from, to),
                    ))
                    .id();
            }
            VisualType::Line {
                color,
                speed,
                thickness,
                length,
            } => {
                let mesh = mesh.add(Rectangle::new(length, thickness)).into();
                let mat = mat.add(color);

                return commands
                    .spawn((
                        CommonAttackBundle::new(
                            from + (Quat::from_rotation_z(z_rot)
                                .mul_vec3(vec3(length * 0.5, 0.0, 0.0))
                                .truncate()),
                            z_rot,
                            mesh,
                            MeshMaterial2d(mat),
                        ),
                        Moving::new(speed, from, to),
                    ))
                    .id();
            }
        }
    }
}

#[derive(Component)]
pub struct AttackMarker;

#[derive(Bundle)]
pub struct CommonAttackBundle {
    marker: AttackMarker,
    trans: Transform,
    mesh: Mesh2d,
    mat: MeshMaterial2d<ColorMaterial>,
}
impl CommonAttackBundle {
    pub fn new(pos: Vec2, z_rot: f32, mesh: Mesh2d, mat: MeshMaterial2d<ColorMaterial>) -> Self {
        return Self {
            marker: AttackMarker,
            trans: Transform::from_translation(pos.extend(ATTACK_Z))
                .with_rotation(Quat::from_rotation_z(z_rot)),
            mesh,
            mat,
        };
    }
}
