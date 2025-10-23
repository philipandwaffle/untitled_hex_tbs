use std::net::SocketAddr;

use bevy::ecs::component::Component;

#[derive(Component)]
pub struct BackButton;

#[derive(Component)]
pub struct RefreshButton;

#[derive(Component)]
pub struct ServersRoot;

#[derive(Component)]
pub struct ServerListRoot;

#[derive(Component, Default)]
pub struct ServerListMarker;

#[derive(Component, Default)]
pub struct ServerItem;

#[derive(Component)]
pub struct ConnectButton {
    pub address: SocketAddr,
}
