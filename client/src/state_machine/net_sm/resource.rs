use bevy::ecs::resource::Resource;
use common::config::config::ConfigTag;
use my_derive::ConfigTag;
use serde::{Deserialize, Serialize};
use std::net::SocketAddr;

#[derive(Resource, Serialize, Deserialize, ConfigTag)]
pub struct PotentialServers(pub Vec<SocketAddr>);

#[derive(Resource, Default)]
pub struct ValidServers(pub Vec<Server>);

pub struct Server {
    pub address: SocketAddr,
}
impl Server {
    pub fn new(address: SocketAddr) -> Self {
        return Self { address };
    }
}
