use bevy::{
    app::{Plugin, Update},
    ecs::{
        event::EventReader,
        schedule::{Condition, IntoScheduleConfigs, common_conditions::resource_exists},
        system::ResMut,
    },
};
use common::{
    actions::resource::QueuedActions,
    world::{
        hex_map::hex_space::HexSpace,
        unit::{group::Groups, unit::Unit},
    },
};

use crate::actions::{
    events::{DequeueAttackEv, DequeueMovementEv, QueueAttackEv, QueueMovementEv},
    visuals::plugin::VisualsPlugin,
};

pub struct TurnPlugin;
impl Plugin for TurnPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_event::<QueueMovementEv>()
            .add_event::<DequeueMovementEv>()
            .add_event::<QueueAttackEv>()
            .add_event::<DequeueAttackEv>()
            .insert_resource(QueuedActions::default())
            .add_systems(
                Update,
                (
                    queue_movement,
                    dequeue_movement,
                    queue_attacks,
                    dequeue_attack,
                )
                    .run_if(resource_exists::<HexSpace>.and(resource_exists::<Groups<Unit>>))
                    .chain(),
            )
            .add_plugins(VisualsPlugin);
    }
}

fn queue_movement(
    mut movement_events: EventReader<QueueMovementEv>,
    mut queued_actions: ResMut<QueuedActions>,
) {
    for m in movement_events.read() {
        let unit_id = m.unit_id;

        if let Some(moves) = queued_actions.movements.get_mut(&unit_id) {
            moves.push(m.queued_move.clone());
        } else {
            queued_actions
                .movements
                .insert(unit_id, vec![m.queued_move.clone()]);
        }
    }
}

fn dequeue_movement(
    mut dequeue_movement_ev: EventReader<DequeueMovementEv>,
    mut queued_actions: ResMut<QueuedActions>,
    mut groups: ResMut<Groups<Unit>>,
) {
    for ev in dequeue_movement_ev.read() {
        if let Some(moves) = queued_actions.movements.get_mut(&ev.unit_id) {
            moves.pop();
            groups.get_unit_mut(&ev.unit_id).apply_move_cost(true, 1);
        }
    }
}

fn queue_attacks(
    mut attack_events: EventReader<QueueAttackEv>,
    mut queued_actions: ResMut<QueuedActions>,
) {
    for a in attack_events.read() {
        if let Some(attacks) = queued_actions.attacks.get_mut(&a.unit_id) {
            attacks.push(a.queued_attack.clone());
        } else {
            queued_actions
                .attacks
                .insert(a.unit_id, vec![a.queued_attack.clone()]);
        }
    }
}

fn dequeue_attack(
    mut dequeue_attack_ev: EventReader<DequeueAttackEv>,
    mut queued_actions: ResMut<QueuedActions>,
    mut groups: ResMut<Groups<Unit>>,
) {
    for ev in dequeue_attack_ev.read() {
        if let Some(attacks) = queued_actions.attacks.get_mut(&ev.unit_id) {
            let a = attacks[ev.queued_index].attack.clone();
            groups
                .get_unit_mut(&ev.unit_id)
                .apply_attack_cost(true, a.get_ap_cost());

            attacks.remove(ev.queued_index);
        }
    }
}
