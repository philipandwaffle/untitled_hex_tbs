use bevy::{
    app::{Plugin, PreUpdate},
    asset::Assets,
    ecs::{
        entity::Entity,
        query::With,
        schedule::{
            IntoScheduleConfigs,
            common_conditions::{resource_added, resource_removed},
        },
        system::{Commands, Query, Res, ResMut},
    },
};
use common::world::hex_map::hex_space::HexSpace;

use crate::{
    assets::handles::Handles,
    highlight::asset::HighlightMat,
    spawnable::Spawnable,
    world::hex_map::{
        hex::plugin::HexPlugin,
        hex_space::{HexEnts, HexSpaceBundle},
    },
};

pub struct HexMapPlugin;
impl Plugin for HexMapPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_plugins(HexPlugin)
            .add_systems(
                PreUpdate,
                setup_hex_space.run_if(resource_added::<HexSpace>),
            )
            .add_systems(
                PreUpdate,
                despawn_hex_space.run_if(resource_removed::<HexSpace>),
            );
    }
}

fn setup_hex_space(
    hex_space: Res<HexSpace>,
    handles: Res<Handles>,
    mut mats: ResMut<Assets<HighlightMat>>,
    mut commands: Commands,
) {
    HexSpaceBundle::new().spawn(&mut commands, (&handles, &hex_space, &mut mats));
}

fn despawn_hex_space(hex_space_root: Query<Entity, With<HexEnts>>, mut commands: Commands) {
    if let Ok(root) = hex_space_root.single() {
        commands.entity(root).despawn();
    }
}
