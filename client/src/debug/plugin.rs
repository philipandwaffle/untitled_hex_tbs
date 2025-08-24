use std::fmt::Debug;

use bevy::{
    app::{App, Last, Plugin},
    ecs::{
        event::{Event, EventReader},
        schedule::{IntoScheduleConfigs, common_conditions::resource_exists},
    },
    log::info,
};

use crate::{
    actions::events::{QueueAttackEv, QueueMovementEv},
    config::MasterConfig,
    debug::{resource::*, state::StateDebugPlugin},
    highlight::event::*,
    state_machine::turn_sm::event::*,
};

pub struct DebugPlugin;
impl Plugin for DebugPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_plugins((EventDebugPlugin, StateDebugPlugin));
    }
}

pub struct EventDebugPlugin;
impl Plugin for EventDebugPlugin {
    fn build(&self, app: &mut App) {
        let events = app
            .world()
            .get_resource::<MasterConfig>()
            .unwrap()
            .debug
            .events;

        if events.select_unit_ev {
            app.insert_resource(DebugSelectUnitEv);
        }
        if events.select_attack_ev {
            app.insert_resource(DebugSelectAttackEv);
        }
        if events.clear_layer_ev {
            app.insert_resource(DebugClearLayerEv);
        }
        if events.update_hover_ev {
            app.insert_resource(DebugUpdateHoverEv);
        }
        if events.update_traversable_ev {
            app.insert_resource(DebugUpdateTraversableEv);
        }
        if events.update_attackable_ev {
            app.insert_resource(DebugUpdateAttackableEv);
        }
        if events.update_attacking_ev {
            app.insert_resource(DebugUpdateAttackingEv);
        }
        if events.queue_movement_ev {
            app.insert_resource(DebugQueueMovementEv);
        }
        if events.queue_attack_ev {
            app.insert_resource(DebugQueueAttackEv);
        }

        app.add_systems(
            Last,
            (
                debug_event::<SelectUnitEv>.run_if(resource_exists::<DebugSelectUnitEv>),
                debug_event::<SelectAttackEv>.run_if(resource_exists::<DebugSelectAttackEv>),
                debug_event::<ClearLayerEv>.run_if(resource_exists::<DebugClearLayerEv>),
                debug_event::<UpdateHoverEv>.run_if(resource_exists::<DebugUpdateHoverEv>),
                debug_event::<UpdateTraversableEv>
                    .run_if(resource_exists::<DebugUpdateTraversableEv>),
                debug_event::<UpdateAttackableEv>
                    .run_if(resource_exists::<DebugUpdateAttackableEv>),
                debug_event::<UpdateAttackingEv>.run_if(resource_exists::<DebugUpdateAttackingEv>),
                debug_event::<QueueMovementEv>.run_if(resource_exists::<DebugQueueMovementEv>),
                debug_event::<QueueAttackEv>.run_if(resource_exists::<DebugQueueAttackEv>),
            ),
        );
    }
}

fn debug_event<E: Event + Debug>(mut ev: EventReader<E>) {
    for e in ev.read() {
        info!("Received event: {e:?}");
    }
}
