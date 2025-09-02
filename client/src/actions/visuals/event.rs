use bevy::ecs::event::Event;
use common::actions::queued_actions::{QueuedAttack, QueuedMovement};

#[derive(Event, Clone)]
pub struct VisualEv {
    pub unit_id: [usize; 2],
    pub ev_type: VisualEvType,
}

#[derive(Clone)]
pub enum VisualEvType {
    PushMovement { movement: QueuedMovement },
    PopMovement,
    PushAttack { attack: QueuedAttack },
    PopAttack { attack_i: usize },
}
