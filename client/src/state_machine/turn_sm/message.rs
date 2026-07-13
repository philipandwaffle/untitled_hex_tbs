use bevy::ecs::message::Message;
use common::actions::resource::PlayerActions;

#[derive(Message, Debug)]
pub struct SelectUnitEv {
    pub unit_i: Option<usize>,
}
impl SelectUnitEv {
    pub fn new(unit_i: Option<usize>) -> Self {
        return Self { unit_i };
    }
}

#[derive(Message, Debug)]
pub struct SelectAttackEv {
    pub index: Option<usize>,
}
impl SelectAttackEv {
    pub fn new(index: Option<usize>) -> Self {
        return Self { index };
    }
}

#[derive(Message, Debug, Default)]
pub struct EndTurnEv;

#[derive(Message, Debug)]
pub struct ApplyPlayerActionsEv {
    pub turns: Vec<PlayerActions>,
}
impl ApplyPlayerActionsEv {
    pub fn new(turns: Vec<PlayerActions>) -> Self {
        return Self { turns };
    }
}
