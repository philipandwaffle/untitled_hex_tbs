use bevy::{
    app::{App, Plugin, Update},
    ecs::{
        message::{MessageReader, MessageWriter},
        observer::On,
        schedule::{IntoScheduleConfigs, SystemCondition, common_conditions::resource_changed},
        system::{Commands, Res, ResMut},
    },
    log::info,
    math::{IVec3, Vec2, ivec3, vec2},
    state::{
        app::AppExtStates,
        condition::in_state,
        state::{NextState, OnExit},
    },
};
use bevy_renet::{RenetServerEvent, renet::ServerEvent};

use std::{thread::sleep, time::Duration};

use common::{
    actions::resource::{PlayerActions, PlayersActions},
    net::{
        game_state::GameState,
        message::{ClientEv, NetMessage, Payload, PlayerEv, Recipient},
    },
    world::{
        Apply,
        attack::attacks::{AsAttack, grenade::Grenade, gunshot::Gunshot, melee::Melee},
        hex_map::{
            hex::{env::r#type::EnvType, hex::Hex, prop::r#type::PropType},
            hex_map::HexMap,
            hex_space::HexSpace,
        },
        unit::{group::Groups, unit::Unit},
    },
};
use rand::random;

use crate::{
    state_machine::net_sm::{
        message::StartGameEv,
        resource::{ClientList, Player, PlayerList},
        state::NetState,
    },
    ui::client_list::message::{AddClientEv, RemoveClientEv},
};

pub struct NetSMPlugin;
impl Plugin for NetSMPlugin {
    fn build(&self, app: &mut App) {
        app.add_message::<StartGameEv>()
            .init_state::<NetState>()
            .add_observer(await_client_connections)
            .init_resource::<ClientList>()
            .init_resource::<PlayerList>()
            .add_systems(Update, handle_start_game_message)
            .add_systems(OnExit(NetState::AwaitClientConnections), start_game)
            .add_systems(
                Update,
                receive_player_actions
                    .run_if(in_state(NetState::AwaitClientActions))
                    .chain(),
            )
            .add_systems(
                Update,
                players_finished
                    .run_if(
                        in_state(NetState::AwaitClientActions)
                            .and_eager(resource_changed::<PlayerList>),
                    )
                    .chain(),
            )
            .add_systems(
                OnExit(NetState::AwaitClientActions),
                (apply_actions, send_players_actions),
            );
    }
}

fn await_client_connections(
    server_event: On<RenetServerEvent>,
    mut clients: ResMut<ClientList>,
    mut players: ResMut<PlayerList>,
    mut add_client: MessageWriter<AddClientEv>,
    mut remove_client: MessageWriter<RemoveClientEv>,
    mut message: MessageWriter<NetMessage>,
) {
    match **server_event {
        ServerEvent::ClientConnected { client_id } => {
            info!("Client {client_id} connected");

            let group_id = clients.inner.len();
            clients.inner.insert(client_id, group_id);
            players.inner.insert(group_id, Player::new());

            add_client.write(AddClientEv::new(client_id));

            // Give client that just connected all the other client ids
            for c in clients
                .inner
                .keys()
                .into_iter()
                .filter(|c| **c != client_id)
            {
                message.write(NetMessage::new(
                    Recipient::Client(client_id),
                    Payload::ClientMessage(ClientEv::Connect(*c)),
                ));
            }

            // Broadcast to all clients that someone connected
            message.write(NetMessage::new(
                Recipient::AllClients,
                Payload::ClientMessage(ClientEv::Connect(client_id)),
            ));
        }
        ServerEvent::ClientDisconnected { client_id, reason } => {
            info!("Client {client_id} disconnected: {reason}");

            clients.inner.remove(&client_id);
            remove_client.write(RemoveClientEv::new(client_id));

            // Broadcast to all clients that someone disconnected
            message.write(NetMessage::new(
                Recipient::AllClients,
                Payload::ClientMessage(ClientEv::Disconnect(client_id)),
            ));
        }
    }
}

fn handle_start_game_message(
    ev: MessageReader<StartGameEv>,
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
    mut message: MessageWriter<NetMessage>,
) {
    let mut hex_space = HexSpace::new(vec2(1.0, 1.0), Vec2::ZERO);

    // let hexes = space.map.flood_fill(IVec3::ZERO, 10, &vec![], &vec![]);
    let hexes = HexMap::<Hex>::fill(IVec3::ZERO, 10);
    for hex in hexes {
        let env_type = if random::<f32>() <= -0.1 {
            EnvType::Water
        } else {
            EnvType::Grass
        };

        let props = if random::<f32>() <= -0.2 {
            vec![PropType::Wall]
        } else {
            vec![]
        };

        hex_space
            .map
            .inner
            .insert(hex, Hex::default().with_env(env_type).with_props(props));
    }

    let groups = Groups::new(vec![
        vec![
            Unit::new(
                ivec3(-6, 0, 6),
                10,
                10,
                4,
                [Gunshot.as_attack(), Grenade.as_attack(), Melee.as_attack()],
            ),
            // Unit::new(
            //     ivec3(-6, 6, 0),
            //     10,
            //     10,
            //     4,
            //     [Gunshot.as_attack(), Grenade.as_attack(), Melee.as_attack()],
            // ),
        ],
        vec![
            Unit::new(
                ivec3(6, 0, -6),
                10,
                10,
                4,
                [Gunshot.as_attack(), Grenade.as_attack(), Melee.as_attack()],
            ),
            // Unit::new(
            //     ivec3(6, -6, 0),
            //     10,
            //     10,
            //     4,
            //     [Gunshot.as_attack(), Grenade.as_attack(), Melee.as_attack()],
            // ),
        ],
    ]);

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
    mut player_turn: MessageReader<PlayerEv>,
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
        next_state.set(NetState::ProcessActions);
    }
}

fn apply_actions(
    hex_space: ResMut<HexSpace>,
    groups: ResMut<Groups<Unit>>,
    player_list: Res<PlayerList>,
) {
    // Collect players actions
    let players_actions = player_list
        .inner
        .iter()
        .filter(|p| p.actions.is_some())
        .map(|p| p.actions.clone().unwrap())
        .collect::<Vec<PlayerActions>>();

    let mut world = (hex_space.into_inner(), groups.into_inner());

    world.apply_actions(players_actions);
}

fn send_players_actions(player_list: ResMut<PlayerList>, mut message: MessageWriter<NetMessage>) {
    // Easy 'fix' to wait for client to get into correct state
    sleep(Duration::from_secs(1));

    message.write(NetMessage::new(
        Recipient::AllClients,
        Payload::PlayerMessage(PlayerEv::Turns(PlayersActions(
            player_list
                .inner
                .iter()
                .map(|p| p.actions.clone().unwrap_or_default())
                .collect(),
        ))),
    ));
}
