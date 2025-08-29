use bevy::ecs::event::Event;

#[derive(Default, Event)]
pub struct ConnectEv;

#[derive(Default, Event)]
pub struct DisconnectEv;
