use bevy::{
    app::{App, Plugin, Update},
    ecs::schedule::IntoScheduleConfigs,
    state::{app::AppExtStates, condition::in_state},
};

use crate::state_machine::net_sm::state::NetState;

pub struct NetSMPlugin;
impl Plugin for NetSMPlugin {
    fn build(&self, app: &mut App) {
        app.init_state::<NetState>().add_systems(
            Update,
            await_clients.run_if(in_state(NetState::AwaitClients)),
        );
    }
}

fn await_clients() {
    
}
