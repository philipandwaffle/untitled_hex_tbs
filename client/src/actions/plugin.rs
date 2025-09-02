use std::collections::VecDeque;

use bevy::{
    app::{Plugin, Update},
    ecs::{
        event::{EventReader, EventWriter},
        schedule::{Condition, IntoScheduleConfigs, common_conditions::resource_exists},
        system::ResMut,
    },
};
use common::{
    actions::resource::{PlayerActions, UnitActions},
    world::{
        hex_map::hex_space::HexSpace,
        unit::{self, group::Groups, unit::Unit},
    },
};

use crate::actions::{
    // events::{DequeueAttackEv, DequeueMovementEv, QueueAttackEv, QueueMovementEv},
    events::{ActionEv, ActionEvType},
    visuals::{event::VisualEv, plugin::VisualsPlugin},
};

pub struct ActionsPlugin;
impl Plugin for ActionsPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_event::<ActionEv>()
            // .add_event::<QueueMovementEv>()
            //     .add_event::<DequeueMovementEv>()
            //     .add_event::<QueueAttackEv>()
            //     .add_event::<DequeueAttackEv>()
            .insert_resource(PlayerActions::default())
            .add_systems(
                Update,
                (handle_action_ev,)
                    .run_if(resource_exists::<HexSpace>.and(resource_exists::<Groups<Unit>>))
                    .chain(),
            )
            .add_plugins(VisualsPlugin);
    }
}

fn handle_action_ev(
    mut action_ev: EventReader<ActionEv>,
    mut visual_ev: EventWriter<VisualEv>,
    mut player_actions: ResMut<PlayerActions>,
    mut groups: ResMut<Groups<Unit>>,
) {
    for ev in action_ev.read() {
        let unit_id = ev.unit_id;
        let unit_i = unit_id[1];

        if let Some(unit_actions) = player_actions.actions.get_mut(&unit_i) {
            match &ev.ev_type {
                ActionEvType::PushMovement { movement } => {
                    unit_actions.movements.push_back(movement.clone());
                }
                ActionEvType::PopMovement => {
                    unit_actions.movements.pop_front();
                    groups.get_unit_mut(&unit_id).apply_move_cost(true, 1);
                }
                ActionEvType::PushAttack { attack } => {
                    unit_actions.attacks.push(attack.clone());
                }
                ActionEvType::PopAttack { attack_i } => {
                    let a = unit_actions.attacks[*attack_i].attack.clone();
                    groups
                        .get_unit_mut(&unit_id)
                        .apply_attack_cost(true, a.get_ap_cost());

                    unit_actions.attacks.remove(*attack_i);
                }
            }
        } else {
            match &ev.ev_type {
                ActionEvType::PushMovement { movement } => {
                    player_actions.actions.insert(
                        unit_i,
                        UnitActions::default().with_movement(movement.clone()),
                    );
                }
                ActionEvType::PushAttack { attack } => {
                    player_actions
                        .actions
                        .insert(unit_i, UnitActions::default().with_attack(attack.clone()));
                }
                _ => {}
            }
        }
        visual_ev.write(ev.clone().into());
    }
}
