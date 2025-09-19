use bevy::{ecs::bundle::Bundle, math::Vec2, transform::components::Transform};
use bevy_hanabi::ParticleEffect;

use crate::{consts::EFFECT_Z, particle_effects::component::Lifetime};

#[derive(Bundle)]
pub struct ParticleEffectBundle {
    trans: Transform,
    effect: ParticleEffect,
    lifetime: Lifetime,
}
impl ParticleEffectBundle {
    pub fn new(pos: Vec2, lifetime: f32, effect: ParticleEffect) -> Self {
        return Self {
            trans: Transform::from_translation(pos.extend(EFFECT_Z)),
            effect,
            lifetime: Lifetime::new(lifetime),
        };
    }
}
