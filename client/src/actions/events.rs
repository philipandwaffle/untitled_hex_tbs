use bevy::{asset::uuid::Uuid, ecs::event::Event};
use common::{
    actions::queued_actions::{QueuedAttack, QueuedMovement},
    world::unit::unit_id::UnitId,
};

#[derive(Event, Clone)]
pub struct ActionEv {
    pub unit_id: UnitId,
    pub ev_type: ActionEvType,
}

#[derive(Clone)]
pub enum ActionEvType {
    PushMovement { movement: QueuedMovement },
    PopMovement,
    PushAttack { id: Uuid, attack: QueuedAttack },
    PopAttack { id: Uuid },
}
