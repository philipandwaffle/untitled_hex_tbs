use bevy::{
    app::{Plugin, Update},
    ecs::{
        event::EventReader,
        schedule::{IntoScheduleConfigs, common_conditions::resource_exists},
        system::ResMut,
    },
};
use common::{
    actions::resource::{PlayerActions, UnitActions},
    world::hex_space::HexSpace,
};

use crate::actions::{
    events::{ActionEv, ActionEvType},
    visuals::plugin::VisualsPlugin,
};

pub struct ActionsPlugin;
impl Plugin for ActionsPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_event::<ActionEv>()
            .insert_resource(PlayerActions::default())
            .add_systems(
                Update,
                (handle_action_ev,)
                    .run_if(resource_exists::<HexSpace>)
                    .chain(),
            )
            .add_plugins(VisualsPlugin);
    }
}

fn handle_action_ev(
    mut action_ev: EventReader<ActionEv>,
    mut player_actions: ResMut<PlayerActions>,
    mut hex_space: ResMut<HexSpace>,
) {
    for ev in action_ev.read() {
        let unit_id = ev.unit_id;
        let unit_i = unit_id.unit_i;

        if let Some(unit_actions) = player_actions.actions.get_mut(&unit_i) {
            match &ev.ev_type {
                ActionEvType::PushMovement { movement } => {
                    unit_actions.movements.push_back(movement.clone());
                }
                ActionEvType::PopMovement => {
                    unit_actions.movements.pop_back();
                    hex_space
                        .groups
                        .get_unit_mut(&unit_id)
                        .apply_move_cost(true, 1);
                }
                ActionEvType::PushAttack { id, attack } => {
                    unit_actions.attacks.insert(*id, attack.clone());
                }
                ActionEvType::PopAttack { id } => {
                    hex_space
                        .groups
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
