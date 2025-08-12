use std::collections::HashMap;

use bevy::math::IVec3;

use crate::world::hex_map::{
    hex::{EnvType, ICubeHex, PropType},
    hex_space::HexSpace,
};

pub trait Applicator {
    fn get_effected_hexes(&self, target_hex: IVec3, hex_space: &HexSpace) -> HashMap<IVec3, u32>;
    fn apply_effects(&self, target_hex: IVec3, hex_space: &mut HexSpace);
}

pub struct LOSAOE {
    r: u32,
    los_thickness: f32,
    env_filter: Vec<EnvType>,
    prop_filter: Vec<PropType>,
}
impl Applicator for LOSAOE {
    fn get_effected_hexes(&self, target_hex: IVec3, hex_space: &HexSpace) -> HashMap<IVec3, u32> {
        return hex_space
            .map
            .los_fill(
                target_hex,
                self.r,
                self.los_thickness,
                &self.env_filter,
                &self.prop_filter,
            )
            .iter()
            .map(|h| (*h, target_hex.hex_distance(*h)))
            .collect();
    }

    fn apply_effects(&self, target_hex: IVec3, hex_space: &mut HexSpace) {
        todo!()
    }
}
impl LOSAOE {
    pub fn new(
        r: u32,
        los_thickness: f32,
        env_filter: Vec<EnvType>,
        prop_filter: Vec<PropType>,
    ) -> Self {
        return Self {
            r,
            los_thickness,
            env_filter,
            prop_filter,
        };
    }
}
