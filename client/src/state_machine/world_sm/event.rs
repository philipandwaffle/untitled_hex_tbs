use bevy::ecs::event::Event;

#[derive(Debug, Event)]
pub struct ApplyPlayersActionsEv;

#[derive(Debug, Event)]
pub struct MoveUnitsEv;

#[derive(Debug, Event)]
pub struct DeadUnitEv(pub [usize; 2]);

#[derive(Debug, Event)]
pub struct FinishedMoveUnitsEv;
