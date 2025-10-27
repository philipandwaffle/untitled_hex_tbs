use bevy::ecs::event::Event;
use common::world::unit::unit_id::UnitId;

#[derive(Debug, Event)]
pub struct ApplyPlayersActionsEv;

#[derive(Debug, Event)]
pub struct MoveUnitsEv;

#[derive(Debug, Event)]
pub struct DeadUnitEv(pub UnitId);

#[derive(Debug, Event)]
pub struct FinishedMoveUnitsEv;
