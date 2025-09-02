use std::collections::{HashMap, VecDeque};

use bevy::{
    app::{App, Plugin, Update},
    ecs::{
        event::{EventReader, EventWriter},
        schedule::IntoScheduleConfigs,
        system::{Commands, Res, ResMut},
    },
    log::info,
    math::{IVec3, Vec2, ivec3, vec2},
    state::{
        app::AppExtStates,
        condition::in_state,
        state::{NextState, OnEnter, OnExit},
    },
};
use bevy_renet::renet::ServerEvent;
use common::{
    actions::{queued_actions::QueuedMovement, resource::PlayerActions},
    net::{
        event::{ClientEv, NetMessage, Payload, PlayerEv, Recipient},
        game_state::GameState,
    },
    world::{
        Apply,
        attack::attacks::{AsAttack, grenade::Grenade, gunshot::Gunshot, melee::Melee},
        hex_map::{
            hex::{env::r#type::EnvType, hex::Hex, prop::r#type::PropType},
            hex_map::HexMap,
            hex_space::HexSpace,
        },
        unit::{
            group::{self, Groups},
            unit::Unit,
        },
    },
};
use rand::random;

use crate::{
    state_machine::net_sm::{
        event::StartGameEv,
        resource::{ClientList, Player, PlayerList},
        state::NetState,
    },
    ui::client_list::event::{AddClientEv, RemoveClientEv},
};

pub struct NetSMPlugin;
impl Plugin for NetSMPlugin {
    fn build(&self, app: &mut App) {
        app.add_event::<StartGameEv>()
            .init_state::<NetState>()
            .init_resource::<ClientList>()
            .init_resource::<PlayerList>()
            .add_systems(
                Update,
                (await_client_connections, handle_start_game_event)
                    .run_if(in_state(NetState::AwaitClientConnections)),
            )
            .add_systems(OnExit(NetState::AwaitClientConnections), start_game)
            .add_systems(
                Update,
                (receive_player_actions, players_finished)
                    .run_if(in_state(NetState::AwaitClientActions))
                    .chain(),
            )
            .add_systems(
                OnExit(NetState::AwaitClientActions),
                (apply_actions, send_players_actions),
            );
    }
}

fn await_client_connections(
    mut clients: ResMut<ClientList>,
    mut players: ResMut<PlayerList>,
    mut server_events: EventReader<ServerEvent>,
    mut add_client: EventWriter<AddClientEv>,
    mut remove_client: EventWriter<RemoveClientEv>,
    mut message: EventWriter<NetMessage>,
) {
    for event in server_events.read() {
        match event {
            ServerEvent::ClientConnected { client_id } => {
                info!("Client {client_id} connected");

                let group_id = clients.inner.len();
                clients.inner.insert(*client_id, group_id);
                players.inner.insert(group_id, Player::new());

                add_client.write(AddClientEv::new(*client_id));

                // Give client that just connected all the other client ids
                for c in clients.inner.keys().into_iter().filter(|c| *c != client_id) {
                    message.write(NetMessage::new(
                        Recipient::Client(*client_id),
                        Payload::ClientEvent(ClientEv::Connect(*c)),
                    ));
                }

                // Broadcast to all clients that someone connected
                message.write(NetMessage::new(
                    Recipient::AllClients,
                    Payload::ClientEvent(ClientEv::Connect(*client_id)),
                ));
            }
            ServerEvent::ClientDisconnected { client_id, reason } => {
                info!("Client {client_id} disconnected: {reason}");

                clients.inner.remove(client_id);
                remove_client.write(RemoveClientEv::new(*client_id));

                // Broadcast to all clients that someone disconnected
                message.write(NetMessage::new(
                    Recipient::AllClients,
                    Payload::ClientEvent(ClientEv::Disconnect(*client_id)),
                ));
            }
        }
    }
}

fn handle_start_game_event(
    ev: EventReader<StartGameEv>,
    mut next_state: ResMut<NextState<NetState>>,
) {
    if ev.is_empty() {
        return;
    }
    next_state.set(NetState::AwaitClientActions);
}

fn start_game(
    mut commands: Commands,
    clients: Res<ClientList>,
    mut message: EventWriter<NetMessage>,
) {
    let mut hex_space = HexSpace::new(vec2(1.0, 1.0), Vec2::ZERO);

    // let hexes = space.map.flood_fill(IVec3::ZERO, 10, &vec![], &vec![]);
    let hexes = HexMap::<Hex>::fill(IVec3::ZERO, 10);
    for hex in hexes {
        let env_type = if random::<f32>() <= 0.1 {
            EnvType::Water
        } else {
            EnvType::Grass
        };

        let props = if random::<f32>() <= 0.2 {
            vec![PropType::Wall]
        } else {
            vec![]
        };

        hex_space
            .map
            .inner
            .insert(hex, Hex::default().with_env(env_type).with_props(props));
    }

    let groups = Groups::new(vec![vec![
        Unit::new(
            ivec3(-6, 0, 6),
            10,
            10,
            4,
            [Gunshot.as_attack(), Grenade.as_attack(), Melee.as_attack()],
        ),
        Unit::new(
            ivec3(-6, 6, 0),
            10,
            10,
            4,
            [Gunshot.as_attack(), Grenade.as_attack(), Melee.as_attack()],
        ),
    ],vec![
        Unit::new(
            ivec3(6, 0, -6),
            10,
            10,
            4,
            [Gunshot.as_attack(), Grenade.as_attack(), Melee.as_attack()],
        ),
        Unit::new(
            ivec3(6, -6, 0),
            10,
            10,
            4,
            [Gunshot.as_attack(), Grenade.as_attack(), Melee.as_attack()],
        ),
    ]]);

    for (client_id, group_id) in clients.inner.iter() {
        message.write(NetMessage::new(
            Recipient::Client(*client_id),
            Payload::LoadGame(GameState::new(*group_id, hex_space.clone(), groups.clone())),
        ));
    }

    commands.insert_resource(hex_space);
    commands.insert_resource(groups);
}

fn receive_player_actions(
    mut player_list: ResMut<PlayerList>,
    mut player_turn: EventReader<PlayerEv>,
) {
    if player_turn.is_empty() {
        return;
    }

    for ev in player_turn.read() {
        if let PlayerEv::Turn(player_actions) = ev {
            player_list.inner[player_actions.group_id].actions = Some(player_actions.clone());
        }
    }
}
fn players_finished(player_list: Res<PlayerList>, mut next_state: ResMut<NextState<NetState>>) {
    if player_list
        .inner
        .iter()
        .all(|player| player.actions.is_some())
    {
        next_state.set(NetState::AwaitClientActions);
    }
}

// This is unholy,
// Passing to future phil to worry about ;-;
fn apply_actions(
    hex_space: ResMut<HexSpace>,
    groups: ResMut<Groups<Unit>>,
    player_list: Res<PlayerList>,
) {
    // let mut player_actions = PlayerActions::default();

    // // merge player actions
    // for player in player_list.inner.iter() {
    //     let p = player.clone();

    //     if let Some(actions) = p.actions {
    //         for (unit_id, movement) in actions.movements {
    //             player_actions.movements.insert(unit_id, movement);
    //         }

    //         for (unit_id, attacks) in actions.attacks {
    //             player_actions.attacks.insert(unit_id, attacks);
    //         }
    //     }
    // }

    // let mut world = (hex_space.into_inner(), groups.into_inner());

    // world.apply_hex_effects();
    // while player_actions.movements.iter().all(|(_, m)| !m.is_empty()) {
    //     world.apply_movement_step(&mut player_actions.movements);
    // }
    // world.apply_attacks(player_actions.attacks);
}

fn send_players_actions(mut player_list: ResMut<PlayerList>, mut message: EventWriter<NetMessage>) {
    message.write(NetMessage::new(
        Recipient::AllClients,
        Payload::PlayerEvent(PlayerEv::Turns(
            player_list
                .inner
                .iter()
                .map(|p| p.actions.clone().unwrap_or_default())
                .collect(),
        )),
    ));
}
