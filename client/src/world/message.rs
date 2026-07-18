use bevy::ecs::message::Message;
use common::world::{
    hex_map::hex_space::HexSpace,
    unit::{group::Groups, unit::Unit},
};

use crate::state_machine::game_sm::message::StartGameMsg;

#[derive(Message)]
pub struct SpawnWorldMsg {
    pub hex_space: HexSpace,
    pub groups: Groups<Unit>,
}
impl From<&StartGameMsg> for SpawnWorldMsg {
    fn from(start_game: &StartGameMsg) -> Self {
        return Self {
            hex_space: start_game.inner.hex_space.clone(),
            groups: start_game.inner.groups.clone(),
        };
    }
}

#[derive(Message)]
pub struct DespawnWorldEv;
