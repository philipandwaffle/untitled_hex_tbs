use bevy::{
    app::{Plugin, Startup},
    asset::Assets,
    ecs::system::{Commands, Res, ResMut},
    math::{IVec3, Vec2, vec2},
};
use rand::random;

use crate::{
    assets::handles::Handles,
    highlight::HighlightMat,
    spawnable::Spawnable,
    world::hex_map::{
        hex::{EnvType, Hex},
        hex_map::HexMap,
        hex_space::{HexSpace, HexSpaceBundle},
    },
};

pub mod hex;
pub mod hex_map;
pub mod hex_space;

pub struct HexMapPlugin;
impl Plugin for HexMapPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        let mut space = HexSpace::new(vec2(1.0, 1.0), Vec2::ZERO);

        let hexes = space.map.flood_fill(IVec3::ZERO, 2, &vec![], &vec![]);
        println!("hexes: {hexes:?}");
        for hex in hexes.keys() {
            let env_type = if random::<f32>() <= 0.9 {
                EnvType::Grass
            } else {
                EnvType::Water
            };

            space.map.inner.insert(*hex, Hex::from_env(env_type));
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
