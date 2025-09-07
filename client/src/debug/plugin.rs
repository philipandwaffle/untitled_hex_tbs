use std::fmt::Debug;

use bevy::{
    app::{App, Last, Plugin},
    ecs::{
        event::{Event, EventReader, EventWriter},
        schedule::{IntoScheduleConfigs, common_conditions::resource_exists},
        system::Res,
    },
    input::{ButtonInput, keyboard::KeyCode},
    log::info,
};
use common::debug::DebugSystems;

use crate::{
    config::MasterConfig,
    debug::resource::*,
    highlight::event::*,
    state_machine::{
        game_sm::state::GameState,
        net_sm::{event::ConnectEv, state::NetState},
        turn_sm::{event::*, state::TurnState},
    },
};

pub struct DebugPlugin;
impl Plugin for DebugPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_plugins((DebugShortcutPlugin, EventDebugPlugin));

        DebugSystems::register_log_state::<TurnState>(app);
        DebugSystems::register_log_state::<GameState>(app);
        DebugSystems::register_log_state::<NetState>(app);
    }
}

pub struct DebugShortcutPlugin;
impl DebugShortcutPlugin {
    fn connect_to_server(input: Res<ButtonInput<KeyCode>>, mut ev: EventWriter<ConnectEv>) {
        if input.just_released(KeyCode::Numpad0) {
            ev.write(ConnectEv);
        }
    }
}
impl Plugin for DebugShortcutPlugin {
    fn build(&self, app: &mut App) {
        // app.add_systems(Update, Self::connect_to_server);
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
                // debug_event::<QueueMovementEv>.run_if(resource_exists::<DebugQueueMovementEv>),
                // debug_event::<QueueAttackEv>.run_if(resource_exists::<DebugQueueAttackEv>),
            ),
        );
    }
}

fn debug_event<E: Event + Debug>(mut ev: EventReader<E>) {
    for e in ev.read() {
        info!("Received event: {e:?}");
    }
}
