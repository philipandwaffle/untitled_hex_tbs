use bevy::ecs::message::Message;
use common::world::{
    hex_map::hex_space::HexSpace,
    unit::{group::Groups, unit::Unit},
};

use crate::state_machine::game_sm::message::StartGameEv;

#[derive(Message)]
pub struct SpawnWorldEv {
    pub hex_space: HexSpace,
    pub groups: Groups<Unit>,
}
impl From<&StartGameEv> for SpawnWorldEv {
    fn from(start_game: &StartGameEv) -> Self {
        return Self {
            hex_space: start_game.inner.hex_space.clone(),
            groups: start_game.inner.groups.clone(),
        };
    }
}

#[derive(Message)]
pub struct DespawnWorldEv;
