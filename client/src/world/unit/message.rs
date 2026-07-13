use bevy::ecs::message::Message;

#[derive(Message)]
pub struct MoveUnitEv([usize; 2]);
