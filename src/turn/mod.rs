use bevy::{
    app::{Plugin, Update},
    ecs::{
        event::EventReader,
        system::{Res, ResMut},
    },
};

use crate::{
    state_machine::turn_sm::TurnData,
    turn::{
        events::{QueueAttackEv, QueueMovementEv},
        turn::Turns,
        visuals::VisualsPlugin,
    },
};

pub mod events;
pub mod turn;
mod visuals;

pub struct TurnPlugin;
impl Plugin for TurnPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_event::<QueueMovementEv>()
            .add_event::<QueueAttackEv>()
            .insert_resource(Turns::new(1))
            .add_systems(Update, (queue_movement, queue_attacks))
            .add_plugins(VisualsPlugin);
    }
}

fn queue_movement(
    mut movement_events: EventReader<QueueMovementEv>,
    turn_data: Res<TurnData>,
    mut turns: ResMut<Turns>,
) {
    for m in movement_events.read() {
        turns.inner[turn_data.group_id].push_movement(&m.unit_i, m.queued_move.clone());
    }
}
fn queue_attacks(
    mut attack_events: EventReader<QueueAttackEv>,
    turn_data: Res<TurnData>,
    mut turns: ResMut<Turns>,
) {
    for a in attack_events.read() {
        turns.inner[turn_data.group_id].push_attack(&a.unit_i, a.queued_attack.clone());
    }
}
