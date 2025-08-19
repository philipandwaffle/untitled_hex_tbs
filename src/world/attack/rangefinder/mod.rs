use bevy::math::IVec3;

use crate::world::hex_map::hex_space::HexSpace;

pub mod los;
pub mod melee;

pub trait Rangefinder {
    fn get_attackable(&self, source: IVec3, hex_space: &HexSpace) -> Vec<IVec3>;
    fn in_range(&self, source: IVec3, target: IVec3, hex_space: &HexSpace) -> bool {
        return self.get_attackable(source, hex_space).contains(&target);
    }

    fn clone_rangefinder(&self) -> Box<dyn Rangefinder + Sync + Send>;
}
