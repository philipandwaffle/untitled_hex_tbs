use bevy::math::IVec3;

use crate::world::hex_map::{
    hex::{EnvType, PropType},
    hex_space::HexSpace,
};

pub trait Rangefinder {
    fn get_attackable(&self, source: IVec3, hex_space: &HexSpace) -> Vec<IVec3>;
}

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
}
