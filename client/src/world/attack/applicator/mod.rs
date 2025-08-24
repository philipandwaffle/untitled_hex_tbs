use std::collections::HashMap;

use bevy::math::IVec3;

use crate::world::{effect::Effect, hex_map::hex_space::HexSpace};

pub mod aoe;
pub mod single_target;

pub trait Applicator {
    fn get_effected_hexes(&self, target_hex: IVec3, hex_space: &HexSpace) -> HashMap<IVec3, u32>;
    fn apply_effects(
        &self,
        effects: Vec<Box<dyn Effect + Sync + Send>>,
        target_hex: IVec3,
        hex_space: &mut HexSpace,
    );

    fn clone_applicator(&self) -> Box<dyn Applicator + Sync + Send>;
}
