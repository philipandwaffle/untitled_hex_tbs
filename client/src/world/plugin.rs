use bevy::{
    app::{First, Plugin},
    ecs::{event::EventReader, system::Commands},
    math::{IVec3, Vec2, ivec3, vec2},
};
use common::world::{
    attack::attacks::{AsAttack, grenade::Grenade, gunshot::Gunshot, melee::Melee},
    hex_map::{
        hex::{env::r#type::EnvType, hex::Hex, prop::r#type::PropType},
        hex_map::HexMap,
        hex_space::HexSpace,
    },
    unit::{group::Groups, unit::Unit},
};
use rand::random;

use crate::world::{
    data::WorldDataPlugin,
    event::{DespawnWorldEv, SpawnWorldEv},
    hex_map::plugin::HexMapPlugin,
    unit::plugin::UnitPlugin,
};
pub struct WorldPlugin;
impl Plugin for WorldPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_plugins((HexMapPlugin, WorldDataPlugin, UnitPlugin))
            .add_event::<SpawnWorldEv>()
            .add_event::<DespawnWorldEv>()
            .add_systems(First, (spawn_world, despawn_world));
    }
}

fn spawn_world(mut commands: Commands, mut ev: EventReader<SpawnWorldEv>) {
    for ev in ev.read() {
        commands.insert_resource(ev.hex_space.clone());
        commands.insert_resource(ev.groups.clone());
    }
}

fn despawn_world(mut commands: Commands, mut ev: EventReader<DespawnWorldEv>) {
    for _ in ev.read() {
        commands.remove_resource::<HexSpace>();
        commands.remove_resource::<Groups<Unit>>();
    }
}
