use bevy::{
    app::{Plugin, Update},
    ecs::{
        event::{EventReader, EventWriter},
        schedule::{Condition, IntoScheduleConfigs},
        system::{Commands, ResMut},
    },
    log::error,
    state::{
        app::AppExtStates,
        condition::in_state,
        state::{NextState, OnEnter},
    },
};
use bevy_renet::{
    netcode::{ClientAuthentication, NetcodeClientTransport},
    renet::{ConnectionConfig, RenetClient},
};
use common::{config::config::Config, consts::PROTOCOL_ID};
use std::{io, net::UdpSocket, time::SystemTime};

use crate::state_machine::{
    net_sm::{
        event::{ConnectEv, DisconnectEv, ScanServersEv},
        resource::{PotentialServers, Server, ValidServers},
        state::NetState,
    },
    plugin::SMPlugin,
};

pub struct NetSMPlugin;
impl Plugin for NetSMPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_event::<ScanServersEv>()
            .add_event::<ConnectEv>()
            .add_event::<DisconnectEv>()
            .init_state::<NetState>()
            .add_systems(OnEnter(NetState::ScanningServers), Self::scan_servers)
            .add_systems(
                Update,
                (
                    (|ev: EventReader<ScanServersEv>, states: ResMut<NextState<NetState>>| {
                        SMPlugin::change_state_event(ev, states, NetState::ScanningServers);
                    }),
                    Self::connect_to_server.run_if(in_state(NetState::ListingServers)),
                    Self::disconnect_from_server
                        .run_if(in_state(NetState::InLobby).or(in_state(NetState::InGame))),
                ),
            );
    }
}
impl NetSMPlugin {
    fn scan_servers(mut commands: Commands, mut next_state: ResMut<NextState<NetState>>) {
        let mut valid_servers = ValidServers::default();

        let port = 4000;
        let socket_addr = format!("127.0.0.1:{port}");

        if let Ok(socket) = UdpSocket::bind(socket_addr.clone()) {
            for address in PotentialServers::load_cfg("assets/potential_servers.json")
                .0
                .iter()
            {
                if socket.connect(address).is_ok() {
                    valid_servers.0.push(Server::new(*address));
                }
            }
        } else {
            error!("Unable to bind UDP socket {socket_addr}");
        }
        commands.insert_resource(valid_servers);
        next_state.set(NetState::ListingServers);
    }

    fn connect_to_server(
        mut commands: Commands,
        mut connect_ev: EventReader<ConnectEv>,
        mut next_state: ResMut<NextState<NetState>>,
    ) {
        if connect_ev.is_empty() {
            return;
        }

        if let Some(connect_ev) = connect_ev.read().last() {
            println!("connecting");
            let cur_time = SystemTime::now()
                .duration_since(SystemTime::UNIX_EPOCH)
                .unwrap();
            commands.insert_resource(RenetClient::new(ConnectionConfig::default()));
            commands.insert_resource(
                NetcodeClientTransport::new(
                    cur_time,
                    ClientAuthentication::Unsecure {
                        protocol_id: PROTOCOL_ID,
                        client_id: cur_time.as_micros() as u64, // cba to assign client id safely rn, just shoot and pray
                        server_addr: connect_ev.address,
                        user_data: None,
                    },
                    UdpSocket::bind(connect_ev.address).unwrap(),
                )
                .unwrap(),
            );
            next_state.set(NetState::InLobby);
        }
    }
    fn disconnect_from_server(
        mut ev: EventReader<DisconnectEv>,
        mut client: ResMut<RenetClient>,
        mut next_state: ResMut<NextState<NetState>>,
    ) {
        if ev.is_empty() {
            return;
        }

        if let Some(_) = ev.read().last() {
            client.disconnect();
            println!("{}", client.is_connected());
            next_state.set(NetState::Disabled);
        }
    }
}
