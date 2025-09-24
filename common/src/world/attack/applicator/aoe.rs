use std::collections::HashMap;

use bevy::math::IVec3;
use serde::{Deserialize, Serialize};

use crate::world::{
    attack::applicator::applicator_type::Applicator,
    effect::{Effect, EffectType},
    hex_map::{
        hex::{env::r#type::EnvType, hex_extension::ICubeHex, prop::r#type::PropType},
        hex_space::HexSpace,
    },
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LOSAOE {
    r: u32,
    los_thickness: f32,
    env_filter: Vec<EnvType>,
    prop_filter: Vec<PropType>,
}
impl Applicator for LOSAOE {
    fn get_effected_hexes(
        &self,
        _: IVec3,
        target_hex: IVec3,
        hex_space: &HexSpace,
    ) -> HashMap<IVec3, u32> {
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

    fn apply_effects(
        &self,
        effects: Vec<EffectType>,
        source_hex: IVec3,
        target_hex: IVec3,
        hex_space: &mut HexSpace,
    ) {
        for (hex, dist) in self.get_effected_hexes(source_hex, target_hex, hex_space) {
            let scale = dist as f32 / self.r as f32;
            if let Some(hex) = hex_space.map.get_mut_hex(&hex) {
                hex.apply_effects(effects.iter().map(|e| e.scale(scale)).collect());
            }
        }
    }

    fn as_applicator(&self) -> Box<dyn Applicator> {
        return Box::new(self.clone());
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
