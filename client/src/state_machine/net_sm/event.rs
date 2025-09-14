use bevy::ecs::event::Event;

#[derive(Debug, Default, Event)]
pub struct ConnectEv;

#[derive(Debug, Default, Event)]
pub struct DisconnectEv;
