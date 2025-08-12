// use std::collections::HashMap;

// use bevy::math::IVec3;

// use crate::world::{
//     attack::Attack,
//     effect::Effect,
//     hex_map::{
//         hex::{EnvType, ICubeHex, PropType},
//         hex_space::HexSpace,
//     },
//     unit::unit::Unit,
// };

// pub struct LOSAOE<const NUM_EFFECTS: usize> {
//     name: String,
//     desc: String,
//     effects: [Box<dyn Effect + Send + Sync>; NUM_EFFECTS],
//     scaling_fns: [fn(f32) -> f32; NUM_EFFECTS],
//     env_filter: Vec<EnvType>,
//     prop_filter: Vec<PropType>,
//     ap_cost: u32,
//     range: u32,
//     radius: u32,
// }
// impl<const NUM_EFFECTS: usize> LOSAOE<NUM_EFFECTS> {
//     pub fn new(
//         name: &str,
//         desc: &str,
//         effects: [Box<dyn Effect + Send + Sync>; NUM_EFFECTS],
//         scaling_fns: [fn(f32) -> f32; NUM_EFFECTS],
//         env_filter: Vec<EnvType>,
//         prop_filter: Vec<PropType>,
//         ap_cost: u32,
//         range: u32,
//         radius: u32,
//     ) -> Self {
//         return Self {
//             name: name.to_string(),
//             desc: desc.to_string(),
//             effects,
//             scaling_fns,
//             env_filter,
//             prop_filter,
//             ap_cost,
//             range,
//             radius,
//         };
//     }
// }
// impl<const NUM_EFFECTS: usize> Attack for LOSAOE<NUM_EFFECTS> {
//     fn can_target(&self, source: IVec3, target: IVec3) -> bool {
//         return source.hex_distance(target) <= self.range;
//     }

//     fn get_effected_hexes(&self, target_hex: IVec3, hex_space: &HexSpace) -> HashMap<IVec3, u32> {
//         return hex_space
//             .map
//             .los_fill(
//                 target_hex,
//                 self.radius,
//                 0.1,
//                 &self.env_filter,
//                 &self.prop_filter,
//             )
//             .into_iter()
//             .map(|hex| (hex, hex.hex_distance(target_hex)))
//             .collect::<HashMap<IVec3, u32>>();
//     }

//     fn get_attackable_hexes(&self, source: IVec3, hex_space: &HexSpace) -> Vec<IVec3> {
//         hex_space
//             .map
//             .los_fill(source, self.range, 0.1, &vec![], &vec![PropType::Wall])
//     }

//     fn apply_effects(&self, target_hex: IVec3, hex_space: &mut HexSpace) {
//         let effected_hexes = self.get_effected_hexes(target_hex, hex_space);
//         if let Some(max_dist) = effected_hexes.into_iter().map(|(_, dist)| dist).max() {
//             let max_dist = max_dist as f32;
//             for (hex, dist) in self.get_effected_hexes(target_hex, hex_space) {
//                 let effects = self
//                     .effects
//                     .iter()
//                     .enumerate()
//                     .map(|(i, e)| e.scale(self.scaling_fns[i](dist as f32 / max_dist)))
//                     .collect::<Vec<Box<dyn Effect + Sync + Send>>>();

//                 hex_space
//                     .map
//                     .get_mut_hex(&hex)
//                     .unwrap()
//                     .apply_effects(effects);
//             }
//         }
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
//         return &self.desc;
//     }

//     fn get_name(&self) -> &str {
//         return &self.name;
//     }

//     fn clone_attack(&self) -> Box<dyn Attack + Sync + Send> {
//         return Box::new(Self {
//             name: self.name.clone(),
//             desc: self.desc.clone(),
//             effects: self
//                 .effects
//                 .iter()
//                 .map(|e| e.clone_effect())
//                 .collect::<Vec<Box<dyn Effect + Sync + Send>>>()
//                 .try_into()
//                 .unwrap(),
//             scaling_fns: self.scaling_fns.clone(),
//             env_filter: self.env_filter.clone(),
//             prop_filter: self.prop_filter.clone(),
//             ap_cost: self.ap_cost.clone(),
//             range: self.range.clone(),
//             radius: self.radius.clone(),
//         });
//     }
// }
