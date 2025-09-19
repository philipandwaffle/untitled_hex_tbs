use bevy::{
    app::{Plugin, Startup, Update},
    asset::Assets,
    ecs::{
        entity::Entity,
        system::{Commands, Query, Res, ResMut},
    },
    render::mesh::Mesh,
    time::Time,
};
use bevy_hanabi::EffectAsset;

use crate::particle_effects::{
    component::Lifetime,
    explosion::explosion,
    resource::{ParticleEffectHandles, ParticleEffectType},
};

pub struct ParticleEffectsPlugin;
impl Plugin for ParticleEffectsPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_systems(Startup, Self::setup)
            .add_systems(Update, Self::tick_life);
    }
}
impl ParticleEffectsPlugin {
    fn setup(
        mut commands: Commands,
        mut effects: ResMut<Assets<EffectAsset>>,
        mut meshes: ResMut<Assets<Mesh>>,
    ) {
        let mut particle_effect_handles = ParticleEffectHandles::default();
        particle_effect_handles.insert(
            ParticleEffectType::Explosion,
            explosion(&mut effects, &mut meshes),
        );

        commands.insert_resource(particle_effect_handles);
    }

    fn tick_life(
        mut commands: Commands,
        time: Res<Time>,
        mut lifetimes: Query<(Entity, &mut Lifetime)>,
    ) {
        let dt = time.delta_secs();
        for (ent, mut lifetime) in lifetimes.iter_mut() {
            lifetime.tick(dt);

            if lifetime.is_dead() {
                commands.entity(ent).despawn();
            }
        }
    }
}
