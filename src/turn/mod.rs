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
    world::unit::group::Groups,
};

pub mod events;
pub mod turn;
mod visuals;

pub struct TurnPlugin;
impl Plugin for TurnPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_event::<QueueMovementEv>()
            .add_event::<QueueAttackEv>()
            .insert_resource(Turns::default())
            .add_systems(Update, (queue_movement, queue_attacks))
            .add_plugins(VisualsPlugin);
    }
}

fn queue_movement(
    mut movement_events: EventReader<QueueMovementEv>,
    turn_data: Res<TurnData>,
    groups: Res<Groups>,
    mut turns: ResMut<Turns>,
) {
    for m in movement_events.read() {
        let unit_id = [turn_data.group_id, m.unit_i];
        println!("unit_id: {unit_id:?}");
        let mut valid_movement = false;
        if let Some(last_movement) = turns.moves.get(&unit_id) {
            if let Some(last_move) = last_movement.last() {
                if last_move.to == m.queued_move.from {
                    println!("aa");
                    valid_movement = true;
                }
            }
        } else {
            if groups.get_unit(unit_id).pos_hex == m.queued_move.from {
                println!("aa");
                valid_movement = true;
            }
        }

        if valid_movement {
            if let Some(moves) = turns.moves.get_mut(&unit_id) {
                moves.push(m.queued_move.clone());
            } else {
                turns.moves.insert(unit_id, vec![m.queued_move.clone()]);
            }
        }
    }
}
fn queue_attacks(
    mut attack_events: EventReader<QueueAttackEv>,
    turn_data: Res<TurnData>,
    mut turns: ResMut<Turns>,
) {
    for a in attack_events.read() {
        // turns.inner[turn_data.group_id].push_attack(&a.unit_i, a.queued_attack.clone());
    }
}
