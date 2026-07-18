use bevy::{asset::uuid::Uuid, ecs::message::Message};
use common::actions::queued_actions::{QueuedAttack, QueuedMovement};

#[derive(Message, Clone)]
pub struct ActionMsg {
    pub unit_id: [usize; 2],
    pub ev_type: ActionEvType,
}

#[derive(Clone)]
pub enum ActionEvType {
    PushMovement { movement: QueuedMovement },
    PopMovement,
    PushAttack { id: Uuid, attack: QueuedAttack },
    PopAttack { id: Uuid },
}
