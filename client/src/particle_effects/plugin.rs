use bevy::{
    app::{Plugin, Startup},
    asset::Assets,
    ecs::system::{Commands, ResMut},
};
use bevy_hanabi::EffectAsset;

use crate::particle_effects::{
    explosion::explosion,
    resource::{ParticleEffectHandles, ParticleEffectType},
};

pub struct ParticleEffectsPlugin;
impl Plugin for ParticleEffectsPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_systems(Startup, Self::setup);
    }
}
impl ParticleEffectsPlugin {
    fn setup(mut commands: Commands, mut effects: ResMut<Assets<EffectAsset>>) {
        let mut particle_effect_handles = ParticleEffectHandles::default();
        particle_effect_handles.insert(ParticleEffectType::Explosion, explosion(&mut effects));

        commands.insert_resource(particle_effect_handles);
    }
}
