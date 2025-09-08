use bevy::ecs::event::Event;

#[derive(Debug, Event)]
pub struct MoveUnitsEv;

#[derive(Debug, Event)]
pub struct FinishedMoveUnitsEv;
