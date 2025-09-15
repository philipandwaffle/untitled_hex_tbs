use std::f32::consts::PI;

use crate::{
    consts::ATTACK_Z,
    particle_effects::resource::ParticleEffectType,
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
                        CommonAttackBundle::new(self, from, z_rot_from, mesh, MeshMaterial2d(mat)),
                        Rotating::new(PI * 2.0, z_rot_from, z_rot_to),
                    ))
                    .id();
            }
            VisualType::Explosive { color, speed, r } => {
                let mesh = mesh.add(Circle::new(r)).into();
                let mat = mat.add(color);
                return commands
                    .spawn((
                        CommonAttackBundle::new(self, from, z_rot, mesh, MeshMaterial2d(mat)),
                        Moving::new(speed, from, to),
                    ))
                    .id();
            }
            VisualType::Gunshot {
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
                            self,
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
pub trait AsParticleEffect {
    fn as_particle_effect(&self) -> Option<ParticleEffectType>;
}
impl AsParticleEffect for VisualType {
    fn as_particle_effect(&self) -> Option<ParticleEffectType> {
        return match self {
            VisualType::Melee { color: _ } => None,
            VisualType::Explosive {
                color: _,
                speed: _,
                r: _,
            } => None,
            VisualType::Gunshot {
                color: _,
                speed: _,
                thickness: _,
                length: _,
            } => Some(ParticleEffectType::Explosion),
        };
    }
}

#[derive(Component)]
pub struct AttackMarker {
    visual_type: VisualType,
}
impl AttackMarker {
    pub fn new(visual_type: VisualType) -> Self {
        return Self { visual_type };
    }
}
impl AsParticleEffect for AttackMarker {
    fn as_particle_effect(&self) -> Option<ParticleEffectType> {
        return self.visual_type.as_particle_effect();
    }
}

#[derive(Bundle)]
pub struct CommonAttackBundle {
    marker: AttackMarker,
    trans: Transform,
    mesh: Mesh2d,
    mat: MeshMaterial2d<ColorMaterial>,
}
impl CommonAttackBundle {
    pub fn new(
        visual_type: VisualType,
        pos: Vec2,
        z_rot: f32,
        mesh: Mesh2d,
        mat: MeshMaterial2d<ColorMaterial>,
    ) -> Self {
        return Self {
            marker: AttackMarker::new(visual_type),
            trans: Transform::from_translation(pos.extend(ATTACK_Z))
                .with_rotation(Quat::from_rotation_z(z_rot)),
            mesh,
            mat,
        };
    }
}
