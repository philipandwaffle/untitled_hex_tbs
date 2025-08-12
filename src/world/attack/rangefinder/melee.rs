use bevy::math::IVec3;

use crate::world::{
    attack::rangefinder::Rangefinder,
    hex_map::{
        hex::{EnvType, Hex, PropType},
        hex_map::HexMap,
        hex_space::HexSpace,
    },
};

#[derive(Clone)]
pub struct Melee;
impl Rangefinder for Melee {
    fn get_attackable(&self, source: IVec3, _: &HexSpace) -> Vec<IVec3> {
        return HexMap::<Hex>::ring(source, 1);
    }

    fn clone_rangefinder(&self) -> Box<dyn Rangefinder + Sync + Send> {
        return Box::new(self.clone());
    }
}
