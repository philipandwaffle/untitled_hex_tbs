use std::collections::HashMap;

use bevy::{asset::Handle, ecs::resource::Resource};
use bevy_hanabi::{EffectAsset, ParticleEffect};

#[derive(Resource, Default)]
pub struct ParticleEffectHandles {
    inner: HashMap<ParticleEffectType, Handle<EffectAsset>>,
}
impl ParticleEffectHandles {
    pub fn insert(&mut self, key: ParticleEffectType, value: Handle<EffectAsset>) {
        self.inner.insert(key, value);
    }
    pub fn get_component(&self, key: &ParticleEffectType) -> ParticleEffect {
        return ParticleEffect::new(self.inner[key].clone());
    }
}

#[derive(PartialEq, Eq, Hash)]
pub enum ParticleEffectType {
    Explosion,
}
