use std::collections::HashMap;

use bevy::math::IVec3;
use bevy_inspector_egui::bevy_egui::run_egui_context_pass_loop_system;

use crate::world::{
    effect::{Damage, Effect},
    hex_map::{
        hex::{ICubeHex, Prop},
        hex_space::HexSpace,
    },
    unit::unit::Unit,
};

pub struct LOSAOE<const NUM_EFFECTS: usize> {
    effects: [Box<dyn Effect + Send + Sync>; NUM_EFFECTS],
    scaling_fns: [Box<dyn Fn(f32) -> f32 + Send + Sync>; NUM_EFFECTS],
    ap_cost: u32,
    range: u32,
    radius: u32,
    name: String,
    desc: String,
}
impl<const NUM_EFFECTS: usize> LOSAOE<NUM_EFFECTS> {
    pub fn new(
        effects: [Box<dyn Effect + Send + Sync>; NUM_EFFECTS],
        scaling_fns: [Box<dyn Fn(f32) -> f32 + Send + Sync>; NUM_EFFECTS],
        ap_cost: u32,
        range: u32,
        radius: u32,
        name: String,
        desc: String,
    ) -> Self {
        return Self {
            effects,
            scaling_fns,
            ap_cost,
            range,
            radius,
            name,
            desc,
        };
    }
}
impl<const NUM_EFFECTS: usize> Attack for LOSAOE<NUM_EFFECTS> {
    fn can_target(&self, source: IVec3, target: IVec3) -> bool {
        return source.hex_distance(target) <= self.range;
    }

    fn get_effected_hexes(&self, target_hex: IVec3, hex_space: &HexSpace) -> HashMap<IVec3, u32> {
        return hex_space
            .map
            .los_fill(target_hex, self.radius, 0.1, &vec![], &vec![Prop::Wall])
            .into_iter()
            .map(|hex| (hex, hex.hex_distance(target_hex)))
            .collect::<HashMap<IVec3, u32>>();
    }

    fn apply_effects(&self, target_hex: IVec3, hex_space: &mut HexSpace) {
        let effected_hexes = self.get_effected_hexes(target_hex, hex_space);
        if let Some(max_dist) = effected_hexes.into_iter().map(|(_, dist)| dist).max() {
            let max_dist = max_dist as f32;
            for (hex, dist) in self.get_effected_hexes(target_hex, hex_space) {
                let effects = self
                    .effects
                    .iter()
                    .enumerate()
                    .map(|(i, e)| e.scale(self.scaling_fns[i](dist as f32 / max_dist)))
                    .collect::<Vec<Box<dyn Effect + Sync + Send>>>();

                hex_space
                    .map
                    .get_mut_hex(&hex)
                    .unwrap()
                    .apply_effects(effects);
            }
        }
    }

    fn usable(&self, unit: &Unit) -> bool {
        return self.ap_cost <= unit.cur_ap;
    }

    fn perform(&self, unit: &mut Unit) {
        unit.cur_ap -= self.ap_cost
    }

    fn get_ap_cost(&self) -> u32 {
        return self.ap_cost;
    }

    fn get_description(&self) -> &str {
        return &self.desc;
    }

    fn get_name(&self) -> &str {
        return &self.name;
    }
}

pub struct Grenade {
    damage: Damage,
    ap_cost: u32,
    range: u32,
    radius: u32,
}
impl Default for Grenade {
    fn default() -> Self {
        Self {
            damage: Damage::new(5),
            ap_cost: 2,
            range: 5,
            radius: 3,
        }
    }
}
impl Attack for Grenade {
    fn can_target(&self, source: IVec3, target: IVec3) -> bool {
        return source.hex_distance(target) <= self.range;
    }
    fn get_effected_hexes(&self, target_hex: IVec3, hex_space: &HexSpace) -> HashMap<IVec3, u32> {
        return hex_space
            .map
            .los_fill(target_hex, self.radius, 0.1, &vec![], &vec![Prop::Wall])
            .into_iter()
            .map(|hex| (hex, hex.hex_distance(target_hex)))
            .collect::<HashMap<IVec3, u32>>();
    }

    fn apply_effects(&self, target_hex: IVec3, hex_space: &mut HexSpace) {
        let effected_hexes = self.get_effected_hexes(target_hex, hex_space);
        if let Some(max_dist) = effected_hexes.into_iter().map(|(_, dist)| dist).max() {
            let max_dist = max_dist as f32;
            for (hex, dist) in self.get_effected_hexes(target_hex, hex_space) {
                hex_space
                    .map
                    .get_mut_hex(&hex)
                    .unwrap()
                    .apply_effects(vec![self.damage.scale(max_dist - dist as f32 / max_dist)]);
            }
        }
    }

    fn usable(&self, unit: &Unit) -> bool {
        return self.ap_cost <= unit.cur_ap;
    }

    fn perform(&self, unit: &mut Unit) {
        unit.cur_ap -= self.ap_cost
    }

    fn get_ap_cost(&self) -> u32 {
        return self.ap_cost;
    }

    fn get_description(&self) -> &str {
        return "Throw a grenade with an AOE";
    }

    fn get_name(&self) -> &str {
        return "Grenade";
    }
}

pub struct Melee {}

pub trait Attack {
    fn can_target(&self, source: IVec3, target: IVec3) -> bool;
    fn get_effected_hexes(&self, target_hex: IVec3, hex_space: &HexSpace) -> HashMap<IVec3, u32>;
    fn apply_effects(&self, target_hex: IVec3, hex_space: &mut HexSpace);

    fn usable(&self, unit: &Unit) -> bool;
    fn perform(&self, unit: &mut Unit);

    fn get_ap_cost(&self) -> u32;
    fn get_description(&self) -> &str;
    fn get_name(&self) -> &str;
}
