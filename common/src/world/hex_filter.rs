use serde::{Deserialize, Serialize};

use crate::world::hex_map::hex::{env::r#type::EnvType, hex::Hex, prop::r#type::PropType};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct HexFilter {
    env_filter: Vec<EnvType>,
    prop_filter: Vec<PropType>,
}
impl HexFilter {
    pub fn new(env_filter: Vec<EnvType>, prop_filter: Vec<PropType>) -> Self {
        return Self {
            env_filter,
            prop_filter,
        };
    }

    pub fn matches(&self, hex: &Hex) -> bool {
        hex.matches_filter(&self.env_filter, &self.prop_filter)
    }
}
