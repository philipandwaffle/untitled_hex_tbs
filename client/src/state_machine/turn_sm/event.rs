use bevy::ecs::event::Event;
use common::actions::resource::PlayerActions;

#[derive(Event, Debug)]
pub struct SelectUnitEv {
    pub unit_i: Option<usize>,
}
impl SelectUnitEv {
    pub fn new(unit_i: Option<usize>) -> Self {
        return Self { unit_i };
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
pub struct ApplyPlayerActionsEv {
    pub turns: Vec<PlayerActions>,
}
impl ApplyPlayerActionsEv {
    pub fn new(turns: Vec<PlayerActions>) -> Self {
        return Self { turns };
    }
}

#[derive(Event, Debug)]
pub struct NextTurnEv;
