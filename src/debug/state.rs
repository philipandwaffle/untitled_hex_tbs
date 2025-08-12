use bevy::{
    app::{Last, Plugin},
    ecs::{
        schedule::{IntoScheduleConfigs, common_conditions::resource_changed},
        system::Res,
    },
    log::info,
    state::state::{State, States},
};

use crate::state_machine::turn_sm::state::TurnState;

pub struct StateDebugPlugin;
impl Plugin for StateDebugPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_systems(
            Last,
            log_state_change::<TurnState>.run_if(resource_changed::<State<TurnState>>),
        );
    }
}

fn log_state_change<S: States>(s: Res<State<S>>) {
    info!("Changed to {:?} state", s.get());
}
