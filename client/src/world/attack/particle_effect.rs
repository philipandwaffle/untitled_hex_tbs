use bevy::math::Vec2;
use common::world::attack::post_effect::PostEffect;

use crate::particle_effects::{
    bundle::ParticleEffectBundle,
    resource::{ParticleEffectHandles, ParticleEffectType},
};

pub trait AsParticleEffect {
    fn as_particle_effect_bundle(
        &self,
        pos: Vec2,
        particle_effect_handles: &ParticleEffectHandles,
    ) -> Option<ParticleEffectBundle>;
}

impl AsParticleEffect for PostEffect {
    fn as_particle_effect_bundle(
        &self,
        pos: Vec2,
        particle_effect_handles: &ParticleEffectHandles,
    ) -> Option<ParticleEffectBundle> {
        return match self {
            PostEffect::None => None,
            PostEffect::Melee { color: _ } => None,
            PostEffect::Explosive {
                color: _,
                speed: _,
                r: _,
            } => Some(ParticleEffectBundle::new(
                pos,
                2.5,
                particle_effect_handles.get_component(&ParticleEffectType::Explosion),
            )),
            PostEffect::Gunshot {
                color: _,
                speed: _,
                thickness: _,
                length: _,
            } => None,
        };
    }
}
