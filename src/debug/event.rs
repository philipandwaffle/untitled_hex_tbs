use std::fmt::Debug;

use bevy::{
    app::{Last, Plugin},
    ecs::event::{Event, EventReader},
    log::info,
};

use crate::{
    highlight::{UpdateAttackingEv, UpdateHoverEv, UpdateTraversableEv},
    state_machine::turn_sm::{SelectAttackEv, SelectUnitEv},
    turn::events::{QueueAttackEv, QueueMovementEv},
};

pub struct EventDebugPlugin;
impl Plugin for EventDebugPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        // app.add_systems(
        //     Last,
        //     (debug_event::<SelectUnitEv>, debug_event::<SelectAttackEv>),
        // );
        // app.add_systems(
        //     Last,
        //     (
        //         debug_event::<UpdateHoverEv>,
        //         debug_event::<UpdateTraversableEv>,
        //         debug_event::<UpdateAttackingEv>,
        //     ),
        // );
        app.add_systems(
            Last,
            (debug_event::<QueueMovementEv>, debug_event::<QueueAttackEv>),
        );
    }
}

fn debug_event<E: Event + Debug>(mut ev: EventReader<E>) {
    for e in ev.read() {
        info!("Received event: {e:?}");
    }
}
