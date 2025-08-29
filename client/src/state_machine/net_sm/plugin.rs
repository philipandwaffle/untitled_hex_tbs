use std::{net::UdpSocket, time::SystemTime};

use bevy::{
    app::{Plugin, PostUpdate, Update},
    ecs::{
        event::EventReader,
        schedule::{Condition, IntoScheduleConfigs},
        system::{Commands, ResMut},
    },
    state::{
        app::AppExtStates,
        condition::in_state,
        state::{NextState, OnEnter},
    },
};
use bevy_renet::{
    netcode::{ClientAuthentication, NetcodeClientTransport},
    renet::{ConnectionConfig, DisconnectReason, RenetClient},
};
use common::consts::PROTOCOL_ID;

use crate::state_machine::net_sm::{
    event::{ConnectEv, DisconnectEv},
    state::NetState,
};

pub struct NetSMPlugin;
impl Plugin for NetSMPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_event::<ConnectEv>()
            .add_event::<DisconnectEv>()
            .init_state::<NetState>()
            .add_systems(
                PostUpdate,
                (
                    connect_to_server.run_if(in_state(NetState::Disabled)),
                    disconnect_from_server
                        .run_if(in_state(NetState::InLobby).or(in_state(NetState::InGame))),
                ),
            );
    }
}

fn connect_to_server(
    mut commands: Commands,
    mut ev: EventReader<ConnectEv>,
    mut next_state: ResMut<NextState<NetState>>,
) {
    if ev.is_empty() {
        return;
    }

    if let Some(_) = ev.read().last() {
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
                    server_addr: "127.0.0.1:5000".parse().unwrap(),
                    user_data: None,
                },
                UdpSocket::bind("127.0.0.1:0").unwrap(),
            )
            .unwrap(),
        );
        next_state.set(NetState::InLobby);
    }
}
fn disconnect_from_server(
    mut commands: Commands,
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
        // commands.remove_resource::<NetcodeClientTransport>();
        next_state.set(NetState::Disabled);
    }
}
