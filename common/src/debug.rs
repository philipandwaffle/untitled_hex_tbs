use std::{any::type_name, fmt::Debug};

use bevy::{
    app::{App, Update},
    ecs::{
        message::{Message, MessageReader},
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
        info!(
            "State {} changed to {:?}",
            type_name::<S>().split("::").last().unwrap(),
            s.get()
        );
    }

    pub fn register_log_message<E: Message + Debug>(app: &mut App) {
        app.add_systems(Update, Self::log_Message::<E>);
    }
    fn log_Message<E: Message + Debug>(mut ev: MessageReader<E>) {
        for ev in ev.read() {
            info!("Message {} with {:?}", type_name::<E>(), ev);
        }
    }
}
