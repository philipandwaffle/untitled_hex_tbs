use std::net::SocketAddr;

use bevy::ecs::event::Event;

#[derive(Default, Event)]
pub struct ScanServersEv;

#[derive(Debug, Event)]
pub struct ConnectEv {
    pub address: SocketAddr,
}
impl ConnectEv {
    pub fn new(address: SocketAddr) -> Self {
        return Self { address };
    }
}

#[derive(Debug, Default, Event)]
pub struct DisconnectEv;
