use bevy::{
    app::{First, Plugin},
    ecs::{message::MessageReader, system::Commands},
};
use common::world::{
    hex_map::hex_space::HexSpace,
    unit::{group::Groups, unit::Unit},
};

use crate::world::{
    data::WorldDataPlugin,
    hex_map::plugin::HexMapPlugin,
    message::{DespawnWorldEv, SpawnWorldMsg},
    unit::plugin::UnitPlugin,
};
pub struct WorldPlugin;
impl Plugin for WorldPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_plugins((HexMapPlugin, WorldDataPlugin, UnitPlugin))
            .add_message::<SpawnWorldMsg>()
            .add_message::<DespawnWorldEv>()
            .add_systems(First, (spawn_world, despawn_world));
    }
}

fn spawn_world(mut commands: Commands, mut ev: MessageReader<SpawnWorldMsg>) {
    for ev in ev.read() {
        commands.insert_resource(ev.hex_space.clone());
        commands.insert_resource(ev.groups.clone());
    }
}

fn despawn_world(mut commands: Commands, mut ev: MessageReader<DespawnWorldEv>) {
    for _ in ev.read() {
        commands.remove_resource::<HexSpace>();
        commands.remove_resource::<Groups<Unit>>();
    }
}
