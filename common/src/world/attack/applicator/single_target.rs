use std::collections::HashMap;

use bevy::math::IVec3;
use serde::{Deserialize, Serialize};

use crate::world::{
    attack::applicator::applicator_type::Applicator,
    effect::EffectType,
    hex_map::{
        hex::{env::r#type::EnvType, prop::r#type::PropType},
        hex_space::HexSpace,
    },
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct SingleTarget {
    env_filter: Vec<EnvType>,
    prop_filter: Vec<PropType>,
}
impl Applicator for SingleTarget {
    fn get_effected_hexes(
        &self,
        _: IVec3,
        target_hex: IVec3,
        hex_space: &HexSpace,
    ) -> HashMap<IVec3, u32> {
        let mut hexes = HashMap::new();
        if let Some(hex) = hex_space.map.get_hex(&target_hex) {
            if !hex.matches_filter(&self.env_filter, &self.prop_filter) {
                hexes.insert(target_hex, 0);
            }
        }
        return hexes;
    }

    fn apply_effects(
        &self,
        effects: Vec<EffectType>,
        source_hex: IVec3,
        target_hex: IVec3,
        hex_space: &mut HexSpace,
    ) {
        let binding = self.get_effected_hexes(source_hex, target_hex, hex_space);
        if let Some((hex_pos, _)) = binding.iter().last() {
            if let Some(hex) = hex_space.map.get_mut_hex(hex_pos) {
                hex.apply_effects(effects);
            }
        }
    }

    fn as_applicator(&self) -> Box<dyn Applicator> {
        return Box::new(self.clone());
    }
}
impl SingleTarget {
    pub fn new(env_filter: Vec<EnvType>, prop_filter: Vec<PropType>) -> Self {
        return Self {
            env_filter,
            prop_filter,
        };
    }
}
