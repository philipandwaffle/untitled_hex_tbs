use bevy::{
    app::{Plugin, Startup},
    asset::Assets,
    ecs::system::{Commands, Res, ResMut},
    math::{IVec3, Vec2, vec2},
};
use rand::random;

use crate::{
    assets::handles::Handles,
    highlight::asset::HighlightMat,
    spawnable::Spawnable,
    world::hex_map::{
        hex::{env::r#type::EnvType, hex::Hex, plugin::HexPlugin, prop::r#type::PropType},
        hex_map::HexMap,
        hex_space::{HexSpace, HexSpaceBundle},
    },
};

pub struct HexMapPlugin;
impl Plugin for HexMapPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_plugins(HexPlugin);

        let mut space = HexSpace::new(vec2(1.0, 1.0), Vec2::ZERO);

        // let hexes = space.map.flood_fill(IVec3::ZERO, 10, &vec![], &vec![]);
        let hexes = HexMap::<Hex>::fill(IVec3::ZERO, 10);
        let ring = HexMap::<Hex>::ring(IVec3::ZERO, 3);
        for hex in hexes {
            let env_type = if random::<f32>() <= 0.7 {
                EnvType::Grass
            } else {
                EnvType::Water
            };

            let props = if random::<f32>() <= 0.2 {
                vec![PropType::Wall]
            } else {
                vec![]
            };
            // let props = if ring.contains(&hex) {
            //     vec![PropType::Wall]
            // } else {
            //     vec![]
            // };

            space
                .map
                .inner
                .insert(hex, Hex::default().with_env(env_type).with_props(props));
        }

        app.insert_resource(space)
            .add_systems(Startup, setup_hex_space);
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
