use bevy::math::IVec3;
use serde::{Deserialize, Serialize};

use crate::world::{
    attack::rangefinder::{los::LineOfSight, melee::Melee},
    hex_map::hex_space::HexSpace,
};

pub mod los;
pub mod melee;

#[derive(Debug, Clone, Serialize, Deserialize)]
pub enum RangeFinderType {
    Melee(Melee),
    LineOfSight(LineOfSight),
}
impl Rangefinder for RangeFinderType {
    fn get_attackable(&self, source: IVec3, hex_space: &HexSpace) -> Vec<IVec3> {
        self.as_rangefinder().get_attackable(source, hex_space)
    }

    fn in_range(&self, source: IVec3, target: IVec3, hex_space: &HexSpace) -> bool {
        return self.as_rangefinder().in_range(source, target, hex_space);
    }

    fn as_rangefinder(&self) -> Box<dyn Rangefinder> {
        match self {
            RangeFinderType::Melee(melee) => melee.as_rangefinder(),
            RangeFinderType::LineOfSight(line_of_sight) => line_of_sight.as_rangefinder(),
        }
    }
}

pub trait Rangefinder {
    fn get_attackable(&self, source: IVec3, hex_space: &HexSpace) -> Vec<IVec3>;
    fn in_range(&self, source: IVec3, target: IVec3, hex_space: &HexSpace) -> bool {
        return self.get_attackable(source, hex_space).contains(&target);
    }

    fn as_rangefinder(&self) -> Box<dyn Rangefinder>;
}
