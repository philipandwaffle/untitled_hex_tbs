use bevy::ecs::component::Component;

#[derive(Component)]
pub struct LobbyRoot;

#[derive(Component)]
pub struct ClientListRoot;

#[derive(Component, Default)]
pub struct ClientListMarker;

#[derive(Component)]
pub struct DisconnectButton;

#[derive(Component)]
pub struct ConnectButton;

#[derive(Component)]
pub struct BackButton;
