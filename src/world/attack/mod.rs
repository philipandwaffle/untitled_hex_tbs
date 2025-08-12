use std::collections::HashMap;

use bevy::math::IVec3;

mod applicator;
pub mod attacks;
// mod foo;
mod line_of_sight;
mod rangefinder;

// use crate::world::{
//     attack::{applicator::Applicator, rangefinder::Rangefinder},
//     effect::{Damage, Effect},
//     hex_map::{
//         hex::{ICubeHex, PropType},
//         hex_space::HexSpace,
//     },
//     unit::unit::Unit,
// };

// #[derive(Clone)]
// pub struct Grenade {
//     damage: Damage,
//     ap_cost: u32,
//     range: u32,
//     radius: u32,
// }
// impl Default for Grenade {
//     fn default() -> Self {
//         Self {
//             damage: Damage::new(5),
//             ap_cost: 2,
//             range: 5,
//             radius: 3,
//         }
//     }
// }
// impl Attack for Grenade {
//     fn can_target(&self, source: IVec3, target: IVec3) -> bool {
//         return source.hex_distance(target) <= self.range;
//     }
//     fn get_effected_hexes(&self, target_hex: IVec3, hex_space: &HexSpace) -> HashMap<IVec3, u32> {
//         return hex_space
//             .map
//             .los_fill(target_hex, self.radius, 0.1, &vec![], &vec![PropType::Wall])
//             .into_iter()
//             .map(|hex| (hex, hex.hex_distance(target_hex)))
//             .collect::<HashMap<IVec3, u32>>();
//     }

//     fn apply_effects(&self, target_hex: IVec3, hex_space: &mut HexSpace) {
//         let effected_hexes = self.get_effected_hexes(target_hex, hex_space);
//         if let Some(max_dist) = effected_hexes.into_iter().map(|(_, dist)| dist).max() {
//             let max_dist = max_dist as f32;
//             for (hex, dist) in self.get_effected_hexes(target_hex, hex_space) {
//                 hex_space
//                     .map
//                     .get_mut_hex(&hex)
//                     .unwrap()
//                     .apply_effects(vec![self.damage.scale(max_dist - dist as f32 / max_dist)]);
//             }
//         }
//     }

//     fn get_attackable_hexes(&self, target_hex: IVec3, hex_space: &HexSpace) -> Vec<IVec3> {
//         return hex_space
//             .map
//             .flood_fill(target_hex, self.radius, &vec![], &vec![])
//             .keys()
//             .map(|h| *h)
//             .collect();
//     }

//     fn usable(&self, unit: &Unit) -> bool {
//         return self.ap_cost <= unit.cur_ap;
//     }

//     fn perform(&self, unit: &mut Unit) {
//         unit.cur_ap -= self.ap_cost
//     }

//     fn get_ap_cost(&self) -> u32 {
//         return self.ap_cost;
//     }

//     fn get_description(&self) -> &str {
//         return "Throw a grenade with an AOE";
//     }

//     fn get_name(&self) -> &str {
//         return "Grenade";
//     }

//     fn clone_attack(&self) -> Box<dyn Attack + Sync + Send> {
//         return Box::new(self.clone());
//     }
// }

// pub struct Melee {}

// pub trait A: Applicator + Rangefinder {}

// pub trait Attack {
//     fn can_target(&self, source: IVec3, target: IVec3) -> bool;
//     fn get_effected_hexes(&self, target_hex: IVec3, hex_space: &HexSpace) -> HashMap<IVec3, u32>;
//     fn get_attackable_hexes(&self, target_hex: IVec3, hex_space: &HexSpace) -> Vec<IVec3>;
//     fn apply_effects(&self, target_hex: IVec3, hex_space: &mut HexSpace);

//     fn usable(&self, unit: &Unit) -> bool;
//     fn perform(&self, unit: &mut Unit);

//     fn get_ap_cost(&self) -> u32;
//     fn get_description(&self) -> &str;
//     fn get_name(&self) -> &str;

//     fn clone_attack(&self) -> Box<dyn Attack + Sync + Send>;
// }
