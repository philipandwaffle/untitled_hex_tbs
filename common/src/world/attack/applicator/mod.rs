use std::collections::HashMap;

use bevy::math::IVec3;
use serde::{Deserialize, Serialize};

use crate::world::{
    attack::applicator::{aoe::LOSAOE, single_target::SingleTarget},
    effect::EffectType,
    hex_map::hex_space::HexSpace,
};

pub mod aoe;
pub mod single_target;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ApplicatorType {
    LOSAOE(LOSAOE),
    SingleTarget(SingleTarget),
}
impl Applicator for ApplicatorType {
    fn get_effected_hexes(&self, target_hex: IVec3, hex_space: &HexSpace) -> HashMap<IVec3, u32> {
        return self
            .as_applicator()
            .get_effected_hexes(target_hex, hex_space);
    }

    fn apply_effects(&self, effects: Vec<EffectType>, target_hex: IVec3, hex_space: &mut HexSpace) {
        self.as_applicator()
            .apply_effects(effects, target_hex, hex_space);
    }

    fn as_applicator(&self) -> Box<dyn Applicator> {
        match self {
            ApplicatorType::LOSAOE(losaoe) => losaoe.as_applicator(),
            ApplicatorType::SingleTarget(single_target) => single_target.as_applicator(),
        }
    }
}

pub trait Applicator {
    fn get_effected_hexes(&self, target_hex: IVec3, hex_space: &HexSpace) -> HashMap<IVec3, u32>;
    fn apply_effects(&self, effects: Vec<EffectType>, target_hex: IVec3, hex_space: &mut HexSpace);

    fn as_applicator(&self) -> Box<dyn Applicator>;
}
