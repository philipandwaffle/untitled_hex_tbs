use std::collections::HashMap;

use bevy::math::IVec3;

use crate::world::{
    effect::Effect,
    hex_map::{hex, hex_map::HexMap, hex_space::HexSpace},
};

pub struct EffectApplicator {
    effect: Box<dyn Effect + Sync + Send>,
}

pub struct Grenade {
    name: String,
    effects: Vec<Box<dyn Effect + Sync + Send>>,
    ap_cost: usize,
    range: usize,
    radius: usize,
}

impl Grenade {
    pub fn new(
        name: &str,
        effects: Vec<Box<dyn Effect + Sync + Send>>,
        ap_cost: usize,
        range: usize,
        radius: usize,
    ) -> Self {
        return Self {
            name: name.to_string(),
            effects,
            ap_cost,
            range,
            radius,
        };
    }

    fn get_effected_hexes(&self, target_hex: IVec3, hex_space: &HexSpace) -> HashMap<IVec3, usize> {
        return hex_space
            .map
            .flood_fill(target_hex, self.range, &vec![], &vec![]);
    }

    fn apply_effects(&self, target_hex: IVec3, hex_space: &mut HexSpace) {
        for (hex, dist) in self.get_effected_hexes(target_hex, hex_space) {
            hex_space
                .map
                .get_mut_hex(&hex)
                .unwrap()
                .apply_effects(self.effects.iter().map(|e| e.clone_effect()).collect());
        }
    }
}
// impl Attack for Grenade {
//     fn apply_effects() {
//         todo!()
//     }
// }

pub trait Attack {
    fn get_effected_hexes() -> HashMap<IVec3, usize>;
    fn apply_effects();
}
