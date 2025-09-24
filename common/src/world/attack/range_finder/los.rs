use bevy::math::IVec3;
use serde::{Deserialize, Serialize};

use crate::world::{
    attack::range_finder::range_finder_type::Rangefinder,
    hex_map::{
        hex::{env::r#type::EnvType, prop::r#type::PropType},
        hex_space::HexSpace,
    },
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LineOfSight {
    r: u32,
    los_thickness: f32,
    env_type_filter: Vec<EnvType>,
    prop_filter: Vec<PropType>,
}
impl Rangefinder for LineOfSight {
    fn get_attackable(&self, source: IVec3, hex_space: &HexSpace) -> Vec<IVec3> {
        return hex_space.map.los_fill(
            source,
            self.r,
            self.los_thickness,
            &self.env_type_filter,
            &self.prop_filter,
        );
    }

    fn as_rangefinder(&self) -> Box<dyn Rangefinder> {
        return Box::new(self.clone());
    }
}
impl LineOfSight {
    pub fn new(
        r: u32,
        los_thickness: f32,
        env_type_filter: Vec<EnvType>,
        prop_filter: Vec<PropType>,
    ) -> Self {
        return Self {
            r,
            los_thickness,
            env_type_filter,
            prop_filter,
        };
    }
}
