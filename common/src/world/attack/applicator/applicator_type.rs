use std::collections::HashMap;

use bevy::math::IVec3;
use serde::{Deserialize, Serialize};

use crate::world::{
    attack::applicator::{aoe::LOSAOE, pattern::Pattern, single_target::SingleTarget},
    effect::EffectType,
    hex_map::hex_space::HexSpace,
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum ApplicatorType {
    LOSAOE(LOSAOE),
    SingleTarget(SingleTarget),
    Pattern(Pattern),
}
impl Applicator for ApplicatorType {
    fn get_effected_hexes(
        &self,
        source_hex: IVec3,
        target_hex: IVec3,
        hex_space: &HexSpace,
    ) -> HashMap<IVec3, u32> {
        return self
            .as_applicator()
            .get_effected_hexes(source_hex, target_hex, hex_space);
    }

    fn apply_effects(
        &self,
        effects: Vec<EffectType>,
        source_hex: IVec3,
        target_hex: IVec3,
        hex_space: &mut HexSpace,
    ) {
        self.as_applicator()
            .apply_effects(effects, source_hex, target_hex, hex_space);
    }

    fn as_applicator(&self) -> Box<dyn Applicator> {
        match self {
            ApplicatorType::LOSAOE(losaoe) => losaoe.as_applicator(),
            ApplicatorType::SingleTarget(single_target) => single_target.as_applicator(),
            ApplicatorType::Pattern(pattern) => pattern.as_applicator(),
        }
    }
}

pub trait Applicator {
    fn get_effected_hexes(
        &self,
        source_hex: IVec3,
        target_hex: IVec3,
        hex_space: &HexSpace,
    ) -> HashMap<IVec3, u32>;
    fn apply_effects(
        &self,
        effects: Vec<EffectType>,
        source_hex: IVec3,
        target_hex: IVec3,
        hex_space: &mut HexSpace,
    );

    fn as_applicator(&self) -> Box<dyn Applicator>;
}
