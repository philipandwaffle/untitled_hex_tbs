use bevy::ecs::event::Event;
use common::world::{
    hex_map::hex_space::HexSpace,
    unit::{group::Groups, unit::Unit},
};

use crate::state_machine::turn_sm::event::StartGameEv;

#[derive(Event)]
pub struct SpawnWorldEv {
    pub hex_space: HexSpace,
    pub groups: Groups<Unit>,
}
impl SpawnWorldEv {
    pub fn new(hex_space: HexSpace, groups: Groups<Unit>) -> Self {
        return Self { hex_space, groups };
    }
}
impl From<&StartGameEv> for SpawnWorldEv {
    fn from(start_game: &StartGameEv) -> Self {
        return Self {
            hex_space: start_game.inner.hex_space.clone(),
            groups: start_game.inner.groups.clone(),
        };
    }
}

#[derive(Event)]
pub struct DespawnWorldEv;
