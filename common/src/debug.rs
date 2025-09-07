use bevy::{
    app::{App, Update},
    ecs::{schedule::IntoScheduleConfigs, system::Res},
    log::info,
    state::state::{OnEnter, State, States},
};
use strum::IntoEnumIterator;

pub struct DebugSystems;
impl DebugSystems {
    pub fn register_log_state<S: States + IntoEnumIterator>(app: &mut App) {
        for s in S::iter() {
            app.add_systems(OnEnter(s), Self::log_state::<S>);
        }
    }
    fn log_state<S: States>(s: Res<State<S>>) {
        info!("Changed to {:?} state", s.get());
    }
}
