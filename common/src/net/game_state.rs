use serde::{Deserialize, Serialize};

use crate::world::{
    hex_map::hex_space::HexSpace,
    unit::{group::Groups, unit::Unit},
};

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct GameState {
    pub group_id: usize,
    pub hex_space: HexSpace,
    pub groups: Groups<Unit>,
}
impl GameState {
    pub fn new(group_id: usize, hex_space: HexSpace, groups: Groups<Unit>) -> Self {
        return Self {
            group_id,
            hex_space,
            groups,
        };
    }
}
