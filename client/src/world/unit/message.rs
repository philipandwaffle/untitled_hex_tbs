use bevy::ecs::message::Message;

#[derive(Message)]
pub struct MoveUnitMsg([usize; 2]);
