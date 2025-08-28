use bevy::{
    app::Plugin,
    ecs::{
        event::{Event, EventReader},
        system::ResMut,
    },
    state::state::{FreelyMutableState, NextState, States},
};

use crate::state_machine::{
    game_sm::plugin::GameSMPlugin, net_sm::plugin::NetSMPlugin, turn_sm::plugin::TurnSMPlugin,
};

pub struct SMPlugin;
impl Plugin for SMPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_plugins((GameSMPlugin, TurnSMPlugin, NetSMPlugin));
    }
}
impl SMPlugin {
    pub fn change_state_event<E: Event, S: States + FreelyMutableState>(
        mut ev: EventReader<E>,
        mut states: ResMut<NextState<S>>,
        next_state: S,
    ) {
        if !ev.is_empty() {
            ev.clear();
            states.set(next_state);
        }
    }
}
