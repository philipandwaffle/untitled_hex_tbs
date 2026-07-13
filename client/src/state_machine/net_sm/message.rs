use bevy::ecs::message::Message;

#[derive(Debug, Default, Message)]
pub struct ConnectEv;

#[derive(Debug, Default, Message)]
pub struct DisconnectEv;
