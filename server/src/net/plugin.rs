use std::{net::UdpSocket, time::SystemTime};

use bevy::{
    app::{Plugin, Update},
    ecs::event::{EventReader, EventWriter},
    log::warn,
};
use bevy_renet::{
    RenetServerPlugin,
    netcode::{NetcodeServerPlugin, NetcodeServerTransport, ServerAuthentication, ServerConfig},
    renet::{ConnectionConfig, RenetServer},
};
use common::{
    consts::PROTOCOL_ID,
    net::{
        event::{NetMessage, Payload, PlayerEv, Recipient},
        plugin::ServerNetPlugin,
    },
};

pub struct NetPlugin;
impl Plugin for NetPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        let server_addr = "127.0.0.1:5000";
        app.insert_resource(RenetServer::new(ConnectionConfig::default()));
        app.insert_resource(
            NetcodeServerTransport::new(
                ServerConfig {
                    current_time: SystemTime::now()
                        .duration_since(SystemTime::UNIX_EPOCH)
                        .unwrap(),
                    max_clients: 64,
                    protocol_id: PROTOCOL_ID,
                    public_addresses: vec![server_addr.parse().unwrap()],
                    authentication: ServerAuthentication::Unsecure,
                },
                UdpSocket::bind(server_addr).unwrap(),
            )
            .unwrap(),
        );

        app.add_plugins((ServerNetPlugin, RenetServerPlugin, NetcodeServerPlugin));
        app.add_systems(Update, handle_server_messages);
    }
}

fn handle_server_messages(
    mut ev: EventReader<NetMessage>,
    mut player_turn_ev: EventWriter<PlayerEv>,
) {
    for ev in ev.read() {
        if ev.recipient != Recipient::Internal {
            continue;
        }

        let payload = ev.payload.clone();
        match payload {
            Payload::ClientEvent(_) => {
                warn!("Received ClientEvent from client, should only be sent by server");
            }
            Payload::LoadGame(_) => {
                warn!("Received LoadGame from client, should only be sent by server");
            }
            Payload::PlayerEvent(player_turn) => match player_turn {
                PlayerEv::Turn(player_actions) => {
                    player_turn_ev.write(PlayerEv::Turn(player_actions));
                }
                PlayerEv::Turns(_) => {
                    warn!("Received players turns from client, should only be sent by server");
                }
            },
        }
    }
}
