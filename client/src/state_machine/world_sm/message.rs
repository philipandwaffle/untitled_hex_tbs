use bevy::ecs::message::Message;

#[derive(Debug, Message)]
pub struct ApplyPlayersActionsEv;

#[derive(Debug, Message)]
pub struct MoveUnitsEv;

#[derive(Debug, Message)]
pub struct FinishedMoveUnitsEv;
