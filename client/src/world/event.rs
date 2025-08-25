use bevy::ecs::event::Event;
use common::world::{
    hex_map::hex_space::HexSpace,
    unit::{group::Groups, unit::Unit},
};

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

#[derive(Event)]
pub struct DespawnWorldEv;
