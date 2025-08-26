use bevy::ecs::event::Event;
use common::net::game_state::GameState;

#[derive(Event, Debug)]
pub struct StartGameEv {
    pub inner: GameState,
}
impl StartGameEv {
    pub fn new(inner: GameState) -> Self {
        return Self { inner };
    }
}

#[derive(Event, Debug)]
pub struct SelectUnitEv {
    pub unit: Option<[usize; 2]>,
}
impl SelectUnitEv {
    pub fn new(unit: Option<[usize; 2]>) -> Self {
        return Self { unit };
    }
}

#[derive(Event, Debug)]
pub struct SelectAttackEv {
    pub index: Option<usize>,
}
impl SelectAttackEv {
    pub fn new(index: Option<usize>) -> Self {
        return Self { index };
    }
}

#[derive(Event, Debug)]
pub struct EndTurnEv;
