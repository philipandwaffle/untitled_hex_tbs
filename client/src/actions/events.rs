use bevy::{ecs::event::Event, math::IVec3};
use common::{
    actions::queued_actions::{QueuedAttack, QueuedMovement},
    world::attack::attacks::Attack,
};

use crate::actions::visuals::event::{VisualEv, VisualEvType};

#[derive(Event, Clone)]
pub struct ActionEv {
    pub unit_id: [usize; 2],
    pub ev_type: ActionEvType,
}
impl Into<VisualEv> for ActionEv {
    fn into(self) -> VisualEv {
        match self.ev_type {
            ActionEvType::PushMovement { movement } => VisualEv {
                unit_id: self.unit_id,
                ev_type: VisualEvType::PushMovement { movement },
            },
            ActionEvType::PopMovement => VisualEv {
                unit_id: self.unit_id,
                ev_type: VisualEvType::PopMovement,
            },
            ActionEvType::PushAttack { attack } => VisualEv {
                unit_id: self.unit_id,
                ev_type: VisualEvType::PushAttack { attack },
            },
            ActionEvType::PopAttack { attack_i } => VisualEv {
                unit_id: self.unit_id,
                ev_type: VisualEvType::PopAttack { attack_i },
            },
        }
    }
}

#[derive(Clone)]
pub enum ActionEvType {
    PushMovement { movement: QueuedMovement },
    PopMovement,
    PushAttack { attack: QueuedAttack },
    PopAttack { attack_i: usize },
}

// #[derive(Event, Debug)]
// pub struct QueueMovementEv {
//     pub unit_i: usize,
//     pub queued_move: QueuedMovement,
// }
// impl QueueMovementEv {
//     pub fn new(unit_i: usize, source: IVec3, dest: IVec3) -> Self {
//         return Self {
//             unit_i,
//             queued_move: QueuedMovement::new(source, dest),
//         };
//     }
// }

// #[derive(Event)]
// pub struct DequeueMovementEv {
//     pub unit_i: usize,
// }
// impl DequeueMovementEv {
//     pub fn new(unit_i: usize) -> Self {
//         return Self { unit_i };
//     }
// }

// #[derive(Event, Debug)]
// pub struct QueueAttackEv {
//     pub unit_i: usize,
//     pub queued_attack: QueuedAttack,
// }
// impl QueueAttackEv {
//     pub fn new(unit_i: usize, target: IVec3, attack: Attack) -> Self {
//         return Self {
//             unit_i,
//             queued_attack: QueuedAttack::new(target, attack),
//         };
//     }
// }

// #[derive(Event)]
// pub struct DequeueAttackEv {
//     pub unit_i: usize,
//     pub queued_index: usize,
// }
// impl DequeueAttackEv {
//     pub fn new(unit_i: usize, index: usize) -> Self {
//         return Self {
//             unit_i,
//             queued_index: index,
//         };
//     }
// }
