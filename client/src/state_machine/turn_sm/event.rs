use bevy::ecs::event::Event;
use common::net::event::PlayerTurn;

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

#[derive(Event, Debug, Default)]
pub struct EndTurnEv;

#[derive(Event, Debug)]
pub struct ApplyPlayerTurnsEv {
    pub turns: Vec<PlayerTurn>,
}
impl ApplyPlayerTurnsEv {
    pub fn new(turns: Vec<PlayerTurn>) -> Self {
        return Self { turns };
    }
}
