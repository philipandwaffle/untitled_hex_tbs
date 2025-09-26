use bevy::math::IVec3;
use serde::{Deserialize, Serialize};

use crate::world::{
    attack::range_finder::range_finder_type::Rangefinder,
    hex_filter::HexFilter,
    hex_map::{
        hex::{env::r#type::EnvType, prop::r#type::PropType},
        hex_space::HexSpace,
    },
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct LineOfSight {
    r: u32,
    los_thickness: f32,
    hex_filter: HexFilter,
}
impl Rangefinder for LineOfSight {
    fn get_attackable(&self, source: IVec3, hex_space: &HexSpace) -> Vec<IVec3> {
        return hex_space
            .map
            .los_fill(source, self.r, self.los_thickness, &self.hex_filter);
    }

    fn as_rangefinder(&self) -> Box<dyn Rangefinder> {
        return Box::new(self.clone());
    }
}
impl LineOfSight {
    pub fn new(
        r: u32,
        los_thickness: f32,
        env_filter: Vec<EnvType>,
        prop_filter: Vec<PropType>,
    ) -> Self {
        return Self {
            r,
            los_thickness,
            hex_filter: HexFilter::new(env_filter, prop_filter),
        };
    }
}
