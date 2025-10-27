use std::{collections::HashMap, thread::sleep, time::Duration};

use bevy::{
    app::{App, Plugin, Update},
    ecs::{
        event::{EventReader, EventWriter},
        schedule::{Condition, IntoScheduleConfigs, common_conditions::resource_changed},
        system::{Commands, Res, ResMut},
    },
    log::info,
    math::{Vec2, ivec3, vec2},
    state::{
        app::AppExtStates,
        condition::in_state,
        state::{NextState, OnExit},
    },
};
use bevy_renet::renet::ServerEvent;
use common::{
    actions::resource::PlayersActions,
    config::config::Config,
    net::{
        event::{ClientEv, NetMessage, Payload, PlayerEv, Recipient},
        game_state::GameState,
    },
    world::{
        hex::hex::Hex,
        hex_map::HexMap,
        hex_space::HexSpace,
        unit::{class::UnitClass, group::Groups, unit::Unit, unit_id::UnitId},
    },
};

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
                (
                    Self::await_client_connections,
                    Self::handle_start_game_event,
                )
                    .run_if(in_state(NetState::AwaitClientConnections)),
            )
            .add_systems(OnExit(NetState::AwaitClientConnections), Self::start_game)
            .add_systems(
                Update,
                Self::receive_player_actions
                    .run_if(in_state(NetState::AwaitClientActions))
                    .chain(),
            )
            .add_systems(
                Update,
                Self::players_finished
                    .run_if(
                        in_state(NetState::AwaitClientActions).and(resource_changed::<PlayerList>),
                    )
                    .chain(),
            )
            .add_systems(
                OnExit(NetState::AwaitClientActions),
                (Self::apply_actions, Self::send_players_actions),
            );
    }
}
impl NetSMPlugin {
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
        hex_space.map = HexMap::<Hex>::load_cfg("assets/hex_map/map.json");

        // // let hexes = space.map.flood_fill(IVec3::ZERO, 10, &vec![], &vec![]);
        // let hexes = HexMap::<Hex>::fill(IVec3::ZERO, 10);
        // for hex in hexes {
        //     let env_type = if random::<f32>() <= -0.1 {
        //         EnvType::Water
        //     } else {
        //         EnvType::Grass
        //     };

        //     let props = if random::<f32>() <= -0.2 {
        //         vec![PropType::Wall]
        //     } else {
        //         vec![]
        //     };

        //     hex_space
        //         .map
        //         .inner
        //         .insert(hex, Hex::default().with_env(env_type).with_props(props));
        // }
        let mut units = HashMap::default();
        units.insert(
            UnitId::new(0, 0),
            Into::<Unit>::into(UnitClass::Warrior).with_pos(ivec3(-6, 0, 6)),
        );
        units.insert(
            UnitId::new(0, 1),
            Into::<Unit>::into(UnitClass::Warrior).with_pos(ivec3(-6, 6, 0)),
        );
        units.insert(
            UnitId::new(1, 0),
            Into::<Unit>::into(UnitClass::Warrior).with_pos(ivec3(6, 0, -6)),
        );
        hex_space.groups = Groups::new(units);

        for (client_id, group_id) in clients.inner.iter() {
            message.write(NetMessage::new(
                Recipient::Client(*client_id),
                Payload::LoadGame(GameState::new(*group_id, hex_space.clone())),
            ));
        }

        commands.insert_resource(hex_space);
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
            next_state.set(NetState::ProcessActions);
        }
    }

    fn apply_actions(mut hex_space: ResMut<HexSpace>, mut player_list: ResMut<PlayerList>) {
        let mut players_actions = vec![];
        for player_actions in player_list.inner.iter_mut() {
            players_actions.push(player_actions.actions.clone().unwrap());
            player_actions.actions = None;
        }

        hex_space.apply_actions(players_actions);
    }

    fn send_players_actions(
        player_list: ResMut<PlayerList>,
        mut message: EventWriter<NetMessage>,
        mut next_state: ResMut<NextState<NetState>>,
    ) {
        // Easy 'fix' to wait for client to get into correct state
        sleep(Duration::from_millis(250));

        message.write(NetMessage::new(
            Recipient::AllClients,
            Payload::PlayerEvent(PlayerEv::Turns(PlayersActions(
                player_list
                    .inner
                    .iter()
                    .map(|p| p.actions.clone().unwrap_or_default())
                    .collect(),
            ))),
        ));
        next_state.set(NetState::AwaitClientActions);
    }
}
