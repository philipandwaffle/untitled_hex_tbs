use bevy::{
    app::{First, Plugin, PreUpdate, Update},
    asset::uuid::Uuid,
    ecs::{
        message::{Message, MessageReader, MessageWriter},
        schedule::{IntoScheduleConfigs, SystemCondition, common_conditions::resource_changed},
        system::{Commands, Res, ResMut},
    },
    input::{ButtonInput, mouse::MouseButton},
    state::{
        app::AppExtStates,
        condition::in_state,
        state::{NextState, OnEnter, OnExit},
    },
};

use common::{
    actions::{
        queued_actions::{QueuedAttack, QueuedMovement},
        resource::{PlayerActions, PlayersActions},
    },
    consts::{BLOCKING_ENV_TYPES, BLOCKING_PROP_TYPES},
    net::message::{NetMsg, Payload, PlayerEv, Recipient},
    world::{
        attack::rangefinder::Rangefinder,
        hex_map::hex_space::HexSpace,
        unit::{group::Groups, unit::Unit},
    },
};

use crate::{
    actions::message::{ActionEvType, ActionMsg},
    highlight::{
        layers::Layer,
        message::{ClearLayerMsg, UpdateAttackableMsg, UpdateAttackingMsg, UpdateTraversableEv},
    },
    state_machine::{
        game_sm::message::StartGameMsg,
        plugin::SMPlugin,
        turn_sm::{
            message::{ApplyPlayerActionsMsg, EndTurnMsg, SelectAttackMsg, SelectUnitMsg},
            resource::TurnData,
            state::TurnState,
        },
        world_sm::message::ApplyPlayersActionsEv,
    },
    world::{data::WorldData, message::SpawnWorldMsg},
};

pub struct TurnSMPlugin;
impl Plugin for TurnSMPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_message::<SelectUnitMsg>()
            .add_message::<SelectAttackMsg>()
            .add_message::<EndTurnMsg>()
            .add_message::<ApplyPlayerActionsMsg>()
            .insert_resource(TurnData::default())
            .init_state::<TurnState>()
            .add_systems(Update, load_game.run_if(in_state(TurnState::Disabled)))
            .add_systems(OnEnter(TurnState::AwaitPlayersTurns), end_turn)
            .add_systems(First, select_unit.run_if(in_state(TurnState::SelectUnit)))
            .add_systems(
                OnEnter(TurnState::QueueMovement),
                send_Message::<UpdateTraversableEv>,
            )
            .add_systems(
                First,
                queue_movement.run_if(in_state(TurnState::QueueMovement)),
            )
            .add_systems(OnExit(TurnState::QueueMovement), clear_traversable)
            .add_systems(
                Update,
                send_Message::<UpdateAttackableMsg>.run_if(resource_changed::<TurnData>.and_then(
                    in_state(TurnState::QueueMovement).or_eager(in_state(TurnState::QueueAttack)),
                )),
            )
            .add_systems(First, queue_attack.run_if(in_state(TurnState::QueueAttack)))
            .add_systems(
                First,
                (|ev: MessageReader<EndTurnMsg>, states: ResMut<NextState<TurnState>>| {
                    SMPlugin::change_state_Message(ev, states, TurnState::AwaitPlayersTurns);
                })
                .run_if(
                    SMPlugin::not_in_state(TurnState::Disabled)
                        .or(SMPlugin::not_in_state(TurnState::AwaitPlayersTurns)),
                ),
            )
            .add_systems(
                First,
                insert_player_turns.run_if(in_state(TurnState::AwaitPlayersTurns)),
            )
            .add_systems(PreUpdate, update_turn_data);
    }
}

fn clear_traversable(mut clear_layer_ev: MessageWriter<ClearLayerMsg>) {
    clear_layer_ev.write(ClearLayerMsg::new(Layer::Traversable));
}

fn send_Message<E: Message + Default>(mut ev: MessageWriter<E>) {
    ev.write(E::default());
}

fn load_game(
    mut turn_data: ResMut<TurnData>,
    mut start_game_ev: MessageReader<StartGameMsg>,
    mut spawn_world_ev: MessageWriter<SpawnWorldMsg>,
    mut next_state: ResMut<NextState<TurnState>>,
) {
    if start_game_ev.is_empty() {
        return;
    }

    if let Some(game_state) = start_game_ev.read().last() {
        turn_data.group_i = game_state.inner.group_id;
        spawn_world_ev.write(SpawnWorldMsg::from(game_state));

        next_state.set(TurnState::SelectUnit)
    }
    start_game_ev.clear();
}

fn select_unit(
    mouse_input: Res<ButtonInput<MouseButton>>,
    groups: Res<Groups<Unit>>,
    turn_data: Res<TurnData>,
    world_data: Res<WorldData>,
    mut next_state: ResMut<NextState<TurnState>>,
    mut select_unit_ev: MessageWriter<SelectUnitMsg>,
    mut update_traversable_ev: MessageWriter<UpdateTraversableEv>,
) {
    if mouse_input.just_released(MouseButton::Left) {
        if let Some(cur_hover_hex) = world_data.hover_hex {
            if let Some(unit_id) = groups.find_unit_id(cur_hover_hex) {
                if unit_id[0] == turn_data.group_i {
                    next_state.set(TurnState::QueueMovement);
                    update_traversable_ev.write(UpdateTraversableEv);
                    select_unit_ev.write(SelectUnitMsg::new(Some(unit_id[1])));

                    return;
                }
            }
            select_unit_ev.write(SelectUnitMsg::new(None));
        }
    }
}

fn queue_movement(
    turn_data: Res<TurnData>,
    mouse_input: Res<ButtonInput<MouseButton>>,
    mut groups: ResMut<Groups<Unit>>,
    hex_space: Res<HexSpace>,
    world_data: Res<WorldData>,
    player_actions: Res<PlayerActions>,
    mut next_state: ResMut<NextState<TurnState>>,
    mut select_attack_ev: MessageReader<SelectAttackMsg>,
    mut select_unit_ev: MessageWriter<SelectUnitMsg>,
    mut queue_movement_ev: MessageWriter<ActionMsg>,
    mut update_traversable_ev: MessageWriter<UpdateTraversableEv>,
) {
    if !select_attack_ev.is_empty() {
        for ev in select_attack_ev.read() {
            if ev.index.is_some() {
                next_state.set(TurnState::QueueAttack);
            }
        }
    } else if mouse_input.just_released(MouseButton::Left) {
        if let Some(cur_hover_hex) = world_data.hover_hex {
            let potential_unit = groups.find_unit_id(cur_hover_hex);

            // Selected another unit
            if let Some(unit_id) = potential_unit {
                select_unit_ev.write(SelectUnitMsg::new(Some(unit_id[1])));
                update_traversable_ev.write(UpdateTraversableEv);
                return;
            }

            // Attempt to move unit
            if let Some(unit_id) = turn_data.get_unit_id() {
                let unit_i = unit_id[1];
                let u = groups.get_unit_mut(&unit_id);

                // Calculate path unit will take
                let mut from = u.pos;
                if let Some(unit_actions) = player_actions.get_unit_actions(unit_i) {
                    if let Some(last_move) = unit_actions.movements.back() {
                        from = last_move.to;
                    }
                }
                let path = hex_space.map.a_star(
                    from,
                    cur_hover_hex,
                    &BLOCKING_ENV_TYPES.to_vec(),
                    &BLOCKING_PROP_TYPES.to_vec(),
                );

                if let Some(path_len) = path.len().checked_sub(1) {
                    // If path can't be taken
                    if path_len == 0 || !u.can_move(path_len) {
                        next_state.set(TurnState::SelectUnit);
                        select_unit_ev.write(SelectUnitMsg::new(None));
                        update_traversable_ev.write(UpdateTraversableEv);
                        return;
                    }

                    // Apply cost and queue movement
                    u.apply_move_cost(false, path_len);
                    for i in 0..path_len {
                        queue_movement_ev.write(ActionMsg {
                            unit_id,
                            ev_type: ActionEvType::PushMovement {
                                movement: QueuedMovement::new(path[i], path[i + 1]),
                            },
                        });
                        update_traversable_ev.write(UpdateTraversableEv);
                    }
                } else {
                    next_state.set(TurnState::SelectUnit);
                    select_unit_ev.write(SelectUnitMsg::new(None));
                    update_traversable_ev.write(UpdateTraversableEv);
                }
            }
        }
    }
}

fn queue_attack(
    player_actions: Res<PlayerActions>,
    turn_data: Res<TurnData>,
    mouse_input: Res<ButtonInput<MouseButton>>,
    mut groups: ResMut<Groups<Unit>>,
    hex_space: Res<HexSpace>,
    world_data: Res<WorldData>,
    actions: Res<PlayerActions>,
    mut next_state: ResMut<NextState<TurnState>>,
    mut select_attack_ev_w: MessageWriter<SelectAttackMsg>,
    mut select_unit_ev: MessageWriter<SelectUnitMsg>,
    mut queue_attack_ev: MessageWriter<ActionMsg>,
    mut update_attacking_ev: MessageWriter<UpdateAttackingMsg>,
    mut clear_layer_ev: MessageWriter<ClearLayerMsg>,
) {
    if let Some(unit_id) = turn_data.get_unit_id() {
        // An attack is selected
        if let Some(attack_i) = turn_data.attack_i {
            if let Some(cur_hover_hex) = world_data.hover_hex {
                let unit = groups.get_unit(&unit_id);
                let source = if let Some(final_pos) = player_actions.get_final_unit_pos(&unit_id[1])
                {
                    final_pos
                } else {
                    unit.pos
                };
                let attack = unit.attacks[attack_i].clone();
                let in_range = attack
                    .rangefinder
                    .in_range(source, cur_hover_hex, &hex_space);

                // Update attacking highlights
                if world_data.hover_hex_changed {
                    if in_range {
                        update_attacking_ev.write(UpdateAttackingMsg);
                    } else {
                        clear_layer_ev.write(ClearLayerMsg::new(Layer::Attacking));
                    }
                }

                // Mouse clicked
                if mouse_input.just_pressed(MouseButton::Left) {
                    // A unit on the same team was selected, assume you want to change units
                    if let Some(unit_id) = groups.find_unit_id(cur_hover_hex) {
                        if unit_id[0] == turn_data.group_i {
                            select_unit_ev.write(SelectUnitMsg::new(Some(unit_id[1])));
                            select_attack_ev_w.write(SelectAttackMsg::new(None));

                            next_state.set(TurnState::QueueMovement);
                            return;
                        }
                    }

                    // Check if attack is valid
                    if in_range && unit.can_attack(attack_i) {
                        groups
                            .get_unit_mut(&unit_id)
                            .apply_attack_cost(false, attack.ap_cost);
                        queue_attack_ev.write(ActionMsg {
                            unit_id,
                            ev_type: ActionEvType::PushAttack {
                                id: Uuid::new_v4(),
                                attack: QueuedAttack::new(cur_hover_hex, attack),
                            },
                        });
                    }
                }
            }
        } else if let Some(unit_actions) = actions.actions.get(&unit_id[1]) {
            if unit_actions.attacks.is_empty() {
                next_state.set(TurnState::QueueMovement);
            }
        }
    }
}

fn end_turn(
    mut end_turn: MessageReader<EndTurnMsg>,
    mut message: MessageWriter<NetMsg>,
    turn_data: Res<TurnData>,
    player_actions: Res<PlayerActions>,
) {
    if end_turn.is_empty() {
        return;
    }

    end_turn.clear();
    message.write(NetMsg::new(
        Recipient::Server,
        Payload::PlayerMessage(PlayerEv::Turn(PlayerActions {
            group_id: turn_data.group_i,
            actions: player_actions.actions.clone(),
        })),
    ));
}

fn insert_player_turns(
    mut commands: Commands,
    mut players_turns_ev: MessageReader<ApplyPlayerActionsMsg>,
    mut apply_players_actions_ev: MessageWriter<ApplyPlayersActionsEv>,
    mut next_state: ResMut<NextState<TurnState>>,
) {
    if players_turns_ev.is_empty() {
        return;
    }

    let players_turns = players_turns_ev.read().last().unwrap().turns.clone();
    commands.insert_resource(PlayersActions(players_turns));
    next_state.set(TurnState::ApplyPlayersTurns);
    apply_players_actions_ev.write(ApplyPlayersActionsEv);
}

fn update_turn_data(
    mut turn_data: ResMut<TurnData>,
    mut select_unit_ev: MessageReader<SelectUnitMsg>,
    mut select_attack_ev: MessageReader<SelectAttackMsg>,
) {
    for select_unit in select_unit_ev.read() {
        turn_data.unit_i = select_unit.unit_i
    }
    for select_attack in select_attack_ev.read() {
        turn_data.attack_i = select_attack.index;
    }
}

// fn start_queueing_attack(
//     turn_data: Res<TurnData>,
//     groups: Res<Groups<Unit>>,
//     mut select_attack_ev: MessageReader<SelectAttackEv>,
// ) {
//     if select_attack_ev.is_empty() {
//         if let Some(unit_id) = turn_data.get_unit_id() {
//             groups.get_unit(&unit_id).cur_mp;
//         }
//         return;
//     }
//     select_attack_ev.clear();
// }
