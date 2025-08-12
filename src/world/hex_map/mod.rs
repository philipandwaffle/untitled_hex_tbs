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
        hex::{env::r#type::EnvType, hex::Hex},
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

        // let hexes = space.map.flood_fill(IVec3::ZERO, 10, &vec![], &vec![]);
        let hexes = HexMap::<Hex>::fill(IVec3::ZERO, 10);
        for hex in hexes {
            let env_type = if random::<f32>() <= 0.7 {
                EnvType::Grass
            } else {
                EnvType::Water
            };

            space.map.inner.insert(hex, Hex::from_env(env_type));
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

#[cfg(test)]
mod test_hex_space {
    use bevy::math::IVec3;

    use crate::world::hex_map::{
        hex::{env::r#type::EnvType, hex::Hex, hex_extension::ICubeHex},
        hex_map::HexMap,
    };

    #[test]
    fn flood_fill_dist() {
        let hm = HexMap::<Hex>::new();

        let r = 5;
        for (h, d) in hm.flood_fill(IVec3::ZERO, r, &vec![], &vec![]) {
            assert_eq!(h.hex_distance(IVec3::ZERO), r - d);
        }
    }

    #[test]
    fn flood_fill_blocked() {
        let mut hm = HexMap::<Hex>::new();
        let r = 5;

        for h in HexMap::<Hex>::fill(IVec3::ZERO, r) {
            hm.add_hex(h, Hex::from_env(EnvType::Grass));
        }
        for h in HexMap::<Hex>::ring(IVec3::ZERO, 2) {
            hm.get_mut_hex(&h).unwrap().env_type = EnvType::Water;
        }

        let num_hexes = hm
            .flood_fill(IVec3::ZERO, r, &vec![EnvType::Water], &vec![])
            .len();
        assert_eq!(num_hexes, 7);
    }
}
