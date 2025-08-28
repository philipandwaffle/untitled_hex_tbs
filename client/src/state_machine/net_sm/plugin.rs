use std::{net::UdpSocket, time::SystemTime};

use bevy::{
    app::{Plugin, Update},
    ecs::{
        event::EventReader,
        schedule::IntoScheduleConfigs,
        system::{Commands, ResMut},
    },
    state::{
        app::AppExtStates,
        condition::in_state,
        state::{NextState, OnEnter},
    },
};
use bevy_renet::netcode::{ClientAuthentication, NetcodeClientTransport};
use common::consts::PROTOCOL_ID;

use crate::state_machine::net_sm::{event::ConnectToServerEv, state::NetState};

pub struct NetSMPlugin;
impl Plugin for NetSMPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_event::<ConnectToServerEv>()
            .init_state::<NetState>()
            .add_systems(
                Update,
                connect_to_server.run_if(in_state(NetState::Disabled)),
            )
            .add_systems(OnEnter(NetState::InLobby), getting_group_id);
    }
}

fn connect_to_server(
    mut commands: Commands,
    mut ev: EventReader<ConnectToServerEv>,
    mut next_state: ResMut<NextState<NetState>>,
) {
    if ev.is_empty() {
        return;
    }

    if let Some(ev) = ev.read().last() {
        let cur_time = SystemTime::now()
            .duration_since(SystemTime::UNIX_EPOCH)
            .unwrap();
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

fn getting_group_id(
    mut ev: EventReader<ConnectToServerEv>,
    mut next_state: ResMut<NextState<NetState>>,
) {
    for _ in ev.read() {
        
    }
}
