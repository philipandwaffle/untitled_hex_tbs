use bevy::ecs::message::Message;
use common::actions::resource::PlayerActions;

#[derive(Message, Debug)]
pub struct SelectUnitMsg {
    pub unit_i: Option<usize>,
}
impl SelectUnitMsg {
    pub fn new(unit_i: Option<usize>) -> Self {
        return Self { unit_i };
    }
}

#[derive(Message, Debug)]
pub struct SelectAttackMsg {
    pub index: Option<usize>,
}
impl SelectAttackMsg {
    pub fn new(index: Option<usize>) -> Self {
        return Self { index };
    }
}

#[derive(Message, Debug, Default)]
pub struct EndTurnMsg;

#[derive(Message, Debug)]
pub struct ApplyPlayerActionsMsg {
    pub turns: Vec<PlayerActions>,
}
impl ApplyPlayerActionsMsg {
    pub fn new(turns: Vec<PlayerActions>) -> Self {
        return Self { turns };
    }
}
