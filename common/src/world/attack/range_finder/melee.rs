use bevy::math::IVec3;
use serde::{Deserialize, Serialize};

use crate::world::{
    attack::range_finder::range_finder_type::Rangefinder,
    hex_map::{hex::hex::Hex, hex_map::HexMap, hex_space::HexSpace},
};

#[derive(Debug, Clone, Serialize, Deserialize)]
pub struct Melee;
impl Rangefinder for Melee {
    fn get_attackable(&self, source: IVec3, _: &HexSpace) -> Vec<IVec3> {
        return HexMap::<Hex>::ring(source, 1);
    }

    fn as_rangefinder(&self) -> Box<dyn Rangefinder> {
        return Box::new(self.clone());
    }
}
