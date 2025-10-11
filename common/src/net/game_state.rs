use serde::{Deserialize, Serialize};

use crate::world::hex_space::HexSpace;

#[derive(Debug, Serialize, Deserialize, Clone)]
pub struct GameState {
    pub group_id: usize,
    pub hex_space: HexSpace,
}
impl GameState {
    pub fn new(group_id: usize, hex_space: HexSpace) -> Self {
        return Self {
            group_id,
            hex_space,
        };
    }
}
