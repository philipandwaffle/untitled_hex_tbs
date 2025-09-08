use std::{any::type_name, fmt::Debug};

use bevy::{
    app::{App, Plugin, Update},
    ecs::{
        event::{Event, EventReader, EventRegistry},
        system::Res,
    },
    log::info,
    state::state::{OnEnter, State, States},
};
use strum::IntoEnumIterator;

pub struct LoggingSystems;
impl LoggingSystems {
    pub fn register_log_state<S: States + IntoEnumIterator>(app: &mut App) {
        for s in S::iter() {
            app.add_systems(OnEnter(s), Self::log_state::<S>);
        }
    }
    fn log_state<S: States>(s: Res<State<S>>) {
        info!("Changed {} to {:?}", type_name::<S>(), s.get());
    }

    pub fn register_log_event<E: Event + Debug>(app: &mut App) {
        app.add_systems(Update, Self::log_event::<E>);
    }
    fn log_event<E: Event + Debug>(mut ev: EventReader<E>) {
        for ev in ev.read() {
            info!("Read {} with {:?}", type_name::<E>(), ev);
        }
    }
}
