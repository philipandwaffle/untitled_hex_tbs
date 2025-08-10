use bevy::{
    app::{Last, Plugin, Update},
    ecs::{
        event::EventReader,
        system::{Res, ResMut},
    },
};

use crate::{
    actions::{
        actions::QueuedActions,
        events::{DequeueMovementEv, QueueAttackEv, QueueMovementEv},
        visuals::VisualsPlugin,
    },
    state_machine::turn_sm::TurnData,
    world::unit::group::Groups,
};

pub mod actions;
pub mod events;
mod visuals;

pub struct TurnPlugin;
impl Plugin for TurnPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_event::<QueueMovementEv>()
            .add_event::<DequeueMovementEv>()
            .add_event::<QueueAttackEv>()
            .insert_resource(QueuedActions::default())
            .add_systems(Update, (queue_movement, queue_attacks, dequeue_movement))
            .add_plugins(VisualsPlugin);
    }
}

fn queue_movement(
    mut movement_events: EventReader<QueueMovementEv>,
    mut turns: ResMut<QueuedActions>,
) {
    for m in movement_events.read() {
        let unit_id = m.unit_id;

        if let Some(moves) = turns.movements.get_mut(&unit_id) {
            moves.push(m.queued_move.clone());
        } else {
            turns.movements.insert(unit_id, vec![m.queued_move.clone()]);
        }
    }
}

fn dequeue_movement(
    mut dequeue_movement_ev: EventReader<DequeueMovementEv>,
    turn_data: Res<TurnData>,
    mut turns: ResMut<QueuedActions>,
    mut groups: ResMut<Groups>,
) {
    for _ in dequeue_movement_ev.read() {
        if let Some(unit_id) = turn_data.unit {
            if let Some(moves) = turns.movements.get_mut(&unit_id) {
                moves.pop();
                groups.get_unit_mut(unit_id).apply_move_cost(true, 1);
            }
        }
    }
}

fn queue_attacks(
    mut attack_events: EventReader<QueueAttackEv>,
    turn_data: Res<TurnData>,
    mut turns: ResMut<QueuedActions>,
) {
    for a in attack_events.read() {
        // turns.inner[turn_data.group_id].push_attack(&a.unit_i, a.queued_attack.clone());
    }
}
