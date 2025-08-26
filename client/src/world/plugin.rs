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
        let mut hex_space = HexSpace::new(vec2(1.0, 1.0), Vec2::ZERO);

        // let hexes = space.map.flood_fill(IVec3::ZERO, 10, &vec![], &vec![]);
        let hexes = HexMap::<Hex>::fill(IVec3::ZERO, 10);
        for hex in hexes {
            let env_type = if random::<f32>() <= 0.1 {
                EnvType::Water
            } else {
                EnvType::Grass
            };

            let props = if random::<f32>() <= 0.2 {
                vec![PropType::Wall]
            } else {
                vec![]
            };

            hex_space
                .map
                .inner
                .insert(hex, Hex::default().with_env(env_type).with_props(props));
        }

        let groups = Groups::new(vec![vec![
            Unit::new(
                ivec3(-6, 0, 6),
                10,
                10,
                4,
                [Gunshot.as_attack(), Grenade.as_attack(), Melee.as_attack()],
            ),
            Unit::new(
                ivec3(-6, 6, 0),
                10,
                10,
                4,
                [Gunshot.as_attack(), Grenade.as_attack(), Melee.as_attack()],
            ),
        ]]);

        app.add_plugins((HexMapPlugin, WorldDataPlugin, UnitPlugin))
            .add_event::<SpawnWorldEv>()
            .add_event::<DespawnWorldEv>()
            // .insert_resource(hex_space)
            .insert_resource(groups)
            .add_systems(First, (spawn_world, despawn_world));
    }
}

fn spawn_world(mut commands: Commands, mut ev: EventReader<SpawnWorldEv>) {
    for ev in ev.read() {
        commands.insert_resource(ev.hex_space.clone());
    }
}

fn despawn_world(mut commands: Commands, mut ev: EventReader<DespawnWorldEv>) {
    for _ in ev.read() {
        commands.remove_resource::<HexSpace>();
    }
}
