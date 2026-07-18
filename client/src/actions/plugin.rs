use bevy::{
    app::{Plugin, Update},
    ecs::{
        message::MessageReader,
        schedule::{IntoScheduleConfigs, SystemCondition, common_conditions::resource_exists},
        system::ResMut,
    },
};
use common::{
    actions::resource::{PlayerActions, UnitActions},
    world::{
        hex_map::hex_space::HexSpace,
        unit::{group::Groups, unit::Unit},
    },
};

use crate::actions::{
    message::{ActionMsg, ActionEvType},
    visuals::plugin::VisualsPlugin,
};

pub struct ActionsPlugin;
impl Plugin for ActionsPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_message::<ActionMsg>()
            .insert_resource(PlayerActions::default())
            .add_systems(
                Update,
                (handle_action_ev,)
                    .run_if(resource_exists::<HexSpace>.and_then(resource_exists::<Groups<Unit>>))
                    .chain(),
            )
            .add_plugins(VisualsPlugin);
    }
}

fn handle_action_ev(
    mut action_ev: MessageReader<ActionMsg>,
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
                    unit_actions.movements.pop_back();
                    groups.get_unit_mut(&unit_id).apply_move_cost(true, 1);
                }
                ActionEvType::PushAttack { id, attack } => {
                    unit_actions.attacks.insert(*id, attack.clone());
                }
                ActionEvType::PopAttack { id } => {
                    groups
                        .get_unit_mut(&unit_id)
                        .apply_attack_cost(true, unit_actions.attacks[id].attack.get_ap_cost());

                    unit_actions.attacks.remove(id);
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
                ActionEvType::PushAttack { id, attack } => {
                    player_actions.actions.insert(
                        unit_i,
                        UnitActions::default().with_attack(*id, attack.clone()),
                    );
                }
                _ => {}
            }
        }
    }
}
