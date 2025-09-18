use bevy::{
    app::Plugin,
    ecs::{
        event::{Event, EventReader},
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

    pub fn not_in_state<S: States>(state: S) -> impl FnMut(Option<Res<State<S>>>) -> bool + Clone {
        move |current_state: Option<Res<State<S>>>| match current_state {
            Some(current_state) => *current_state != state,
            None => false,
        }
    }
    pub fn not_in_states<S: States>(states: Vec<S>) -> impl FnMut(Option<Res<State<S>>>) -> bool {
        move |current_state: Option<Res<State<S>>>| match current_state {
            Some(current_state) => states.iter().all(|s| *current_state != *s),
            None => false,
        }
    }
}
