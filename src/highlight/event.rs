use bevy::ecs::event::Event;

#[derive(Event, Debug)]
pub struct UpdateHoverEv;

#[derive(Event, Debug)]
pub struct UpdateTraversableEv;

#[derive(Event, Debug)]
pub struct ClearTraversableEv;

#[derive(Event, Debug)]
pub struct UpdateAttackingEv;
