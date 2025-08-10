use std::fmt::Debug;

use bevy::{
    app::{App, Last, Plugin, Startup},
    ecs::{
        event::{Event, EventReader, event_update_condition},
        resource::Resource,
        schedule::{IntoScheduleConfigs, common_conditions::resource_exists},
        system::Res,
        world,
    },
    gizmos::config,
    log::info,
};

use crate::{
    config::MasterConfig,
    highlight::{UpdateAttackingEv, UpdateHoverEv, UpdateTraversableEv},
    state_machine::turn_sm::{SelectAttackEv, SelectUnitEv},
    actions::events::{QueueAttackEv, QueueMovementEv},
};

#[derive(Resource)]
struct DebugSelectUnitEv;
#[derive(Resource)]
struct DebugSelectAttackEv;
#[derive(Resource)]
struct DebugUpdateHoverEv;
#[derive(Resource)]
struct DebugUpdateTraversableEv;
#[derive(Resource)]
struct DebugUpdateAttackingEv;
#[derive(Resource)]
struct DebugQueueMovementEv;
#[derive(Resource)]
struct DebugQueueAttackEv;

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
        if events.update_hover_ev {
            app.insert_resource(DebugUpdateHoverEv);
        }
        if events.update_traversable_ev {
            app.insert_resource(DebugUpdateTraversableEv);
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
                debug_event::<UpdateHoverEv>.run_if(resource_exists::<DebugUpdateHoverEv>),
                debug_event::<UpdateTraversableEv>
                    .run_if(resource_exists::<DebugUpdateTraversableEv>),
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
