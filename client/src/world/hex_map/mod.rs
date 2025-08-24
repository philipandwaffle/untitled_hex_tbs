pub mod hex;
// pub mod hex_map;
pub mod hex_space;
pub mod plugin;

// #[cfg(test)]
// mod test_hex_space {
//     use bevy::math::IVec3;

//     use crate::world::hex_map::{
//         hex::{env::r#type::EnvType, hex::Hex, hex_extension::ICubeHex},
//         hex_map::HexMap,
//     };

//     #[test]
//     fn flood_fill_dist() {
//         let hm = HexMap::<Hex>::new();

//         let r = 5;
//         for (h, d) in hm.flood_fill(IVec3::ZERO, r, &vec![], &vec![]) {
//             assert_eq!(h.hex_distance(IVec3::ZERO), r - d);
//         }
//     }

//     #[test]
//     fn flood_fill_blocked() {
//         let mut hm = HexMap::<Hex>::new();
//         let r = 5;

//         for h in HexMap::<Hex>::fill(IVec3::ZERO, r) {
//             hm.add_hex(h, Hex::default().with_env(EnvType::Grass));
//         }
//         for h in HexMap::<Hex>::ring(IVec3::ZERO, 2) {
//             hm.get_mut_hex(&h).unwrap().env_type = EnvType::Water;
//         }

//         let num_hexes = hm
//             .flood_fill(IVec3::ZERO, r, &vec![EnvType::Water], &vec![])
//             .len();
//         assert_eq!(num_hexes, 7);
//     }
// }
