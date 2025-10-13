use bevy::{
    app::{Plugin, Update},
    color::Color,
    ecs::{
        children,
        event::{EventReader, EventWriter},
        schedule::IntoScheduleConfigs,
        system::{Commands, Query},
    },
    prelude::SpawnRelated,
    state::state::{OnEnter, OnExit},
    ui::{FlexDirection, Interaction},
};
use common::ui::{
    bundle::ContainerBundle,
    plugin::CommonUIPlugin,
    scrolling_list::{plugin::ScrollingListPlugin, system_set::SpawnScrollingList},
};

use crate::{
    state_machine::{game_sm::state::GameState, net_sm::event::ConnectEv},
    ui::{
        plugin::UIPlugin,
        servers::component::{ConnectButton, ServerListMarker, ServerListRoot, ServersRoot},
    },
};

pub struct ServerListPlugin;
impl Plugin for ServerListPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        ScrollingListPlugin::register::<ServerListRoot, ServerListMarker, u64>(
            app,
            OnEnter(GameState::ServerList),
            "Server List",
        );

        app.add_systems(
            OnEnter(GameState::ServerList),
            Self::spawn_ui.before(SpawnScrollingList),
        )
        .add_systems(
            OnExit(GameState::Lobby),
            UIPlugin::despawn_root::<ServersRoot>,
        )
        .add_systems(Update, (Self::handle_connect_button));
    }
}
impl ServerListPlugin {
    fn spawn_ui(mut commands: Commands) {
        let a = 0.2;
        let root_container = (
            ContainerBundle::default()
                .with_width(100.0)
                .with_height(100.0)
                .with_flex_dir(FlexDirection::Column),
            ServersRoot,
        );

        let top_row_root = ContainerBundle::default()
            .with_width(100.0)
            .with_height(20.0)
            .with_flex_dir(FlexDirection::Row);

        let server_list_root = (
            ServerListRoot,
            ContainerBundle::default()
                .with_width(100.0)
                .with_height(80.0)
                .with_color(Color::hsla(0.0, 0.65, 0.65, a)),
        );

        commands.spawn((root_container, children![top_row_root, server_list_root]));
    }

    fn handle_connect_button(
        buttons: Query<(&Interaction, &ConnectButton)>,
        mut ev: EventWriter<ConnectEv>,
    ) {
        for (i, connect_button) in buttons {
            if *i == Interaction::Pressed {
                ev.write(ConnectEv::new(connect_button.address));
            }
        }
    }
}
