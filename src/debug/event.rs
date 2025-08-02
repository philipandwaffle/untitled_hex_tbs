use std::fmt::Debug;

use bevy::{
    app::{Plugin, PostUpdate},
    ecs::event::{Event, EventReader},
    log::info,
};

use crate::{
    highlight::{UpdateAttackingEv, UpdateHoverEv, UpdateTraversableEv},
    state_machine::turn_sm::{SelectAttackEv, SelectUnitEv},
};

pub struct EventDebugPlugin;
impl Plugin for EventDebugPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_systems(
            PostUpdate,
            (
                debug_event::<SelectUnitEv>,
                debug_event::<SelectAttackEv>,
                debug_event::<UpdateHoverEv>,
                debug_event::<UpdateTraversableEv>,
                debug_event::<UpdateAttackingEv>,
            ),
        );
    }
}

fn debug_event<E: Event + Debug>(mut ev: EventReader<E>) {
    for e in ev.read() {
        info!("Received event: {e:?}");
    }
}
