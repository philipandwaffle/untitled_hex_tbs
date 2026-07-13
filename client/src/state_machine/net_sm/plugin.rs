use std::{net::UdpSocket, time::SystemTime};

use bevy::{
    app::{Plugin, Update},
    ecs::{
        message::MessageReader,
        schedule::{IntoScheduleConfigs, SystemCondition},
        system::{Commands, ResMut},
    },
    state::{app::AppExtStates, condition::in_state, state::NextState},
};
use bevy_renet::{
    RenetClient,
    netcode::{ClientAuthentication, NetcodeClientTransport},
    renet::ConnectionConfig,
};
use common::consts::PROTOCOL_ID;

use crate::state_machine::net_sm::{
    message::{ConnectEv, DisconnectEv},
    state::NetState,
};

pub struct NetSMPlugin;
impl Plugin for NetSMPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_message::<ConnectEv>()
            .add_message::<DisconnectEv>()
            .init_state::<NetState>()
            .add_systems(
                Update,
                (
                    connect_to_server.run_if(in_state(NetState::Disabled)),
                    disconnect_from_server
                        .run_if(in_state(NetState::InLobby).or_eager(in_state(NetState::InGame))),
                ),
            );
    }
}

fn connect_to_server(
    mut commands: Commands,
    mut ev: MessageReader<ConnectEv>,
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
    mut ev: MessageReader<DisconnectEv>,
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
