use std::collections::HashMap;

use bevy::math::IVec3;

use crate::world::{
    attack::applicator::Applicator,
    effect::Effect,
    hex_map::{
        hex::{env::r#type::EnvType, prop::r#type::PropType},
        hex_space::HexSpace,
    },
};

#[derive(Clone)]
pub struct SingleTarget {
    env_filter: Vec<EnvType>,
    prop_filter: Vec<PropType>,
}
impl Applicator for SingleTarget {
    fn get_effected_hexes(&self, target_hex: IVec3, hex_space: &HexSpace) -> HashMap<IVec3, u32> {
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
        effects: Vec<Box<dyn Effect + Sync + Send>>,
        target_hex: IVec3,
        hex_space: &mut HexSpace,
    ) {
        let binding = self.get_effected_hexes(target_hex, hex_space);
        if let Some((hex_pos, _)) = binding.iter().last() {
            if let Some(hex) = hex_space.map.get_mut_hex(hex_pos) {
                hex.apply_effects(effects);
            }
        }
    }

    fn clone_applicator(&self) -> Box<dyn Applicator + Sync + Send> {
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
