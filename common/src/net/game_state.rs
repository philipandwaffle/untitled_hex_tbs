use serde::{Deserialize, Serialize};

use crate::world::{
    hex_map::hex_space::HexSpace,
    unit::{group::Groups, unit::Unit},
};

#[derive(Serialize, Deserialize, Clone)]
pub struct GameState {
    group_id: u64,
    hex_space: HexSpace,
    groups: Groups<Unit>,
}
