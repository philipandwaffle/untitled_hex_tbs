use bevy::{
    app::Plugin,
    ecs::{
        message::{Message, MessageReader},
        system::{Res, ResMut},
    },
    state::state::{FreelyMutableState, NextState, State, States},
};

use crate::state_machine::{
    game_sm::plugin::GameSMPlugin, net_sm::plugin::NetSMPlugin, turn_sm::plugin::TurnSMPlugin,
    world_sm::plugin::WorldSMPlugin,
};

pub struct SMPlugin;
impl Plugin for SMPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_plugins((GameSMPlugin, TurnSMPlugin, NetSMPlugin, WorldSMPlugin));
    }
}
impl SMPlugin {
    pub fn change_state_Message<E: Message, S: States + FreelyMutableState>(
        mut ev: MessageReader<E>,
        mut states: ResMut<NextState<S>>,
        next_state: S,
    ) {
        if !ev.is_empty() {
            ev.clear();
            states.set(next_state);
        }
    }

    pub fn not_in_state<S: States>(state: S) -> impl FnMut(Option<Res<State<S>>>) -> bool + Clone {
        move |current_state: Option<Res<State<S>>>| match current_state {
            Some(current_state) => *current_state != state,
            None => false,
        }
    }
}
