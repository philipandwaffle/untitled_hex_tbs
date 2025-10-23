use bevy::{
    app::{Plugin, Update},
    color::Color,
    ecs::{
        children,
        event::{EventReader, EventWriter},
        query::With,
        schedule::IntoScheduleConfigs,
        system::{Commands, Query, ResMut},
    },
    prelude::SpawnRelated,
    state::{
        condition::in_state,
        state::{NextState, OnEnter, OnExit},
    },
    ui::{FlexDirection, Interaction},
};
use common::ui::{
    bundle::{ButtonContainer, ContainerBundle, TextContainer},
    plugin::CommonUIPlugin,
    scrolling_list::{plugin::ScrollingListPlugin, system_set::SpawnScrollingList},
};

use crate::{
    state_machine::{game_sm::state::GameState, net_sm::event::ConnectEv},
    ui::{
        plugin::UIPlugin,
        servers::component::{
            BackButton, ConnectButton, ServerListMarker, ServerListRoot, ServersRoot,
        },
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
            OnExit(GameState::ServerList),
            UIPlugin::despawn_root::<ServersRoot>,
        )
        .add_systems(
            Update,
            (
                Self::handle_connect_button,
                (|buttons: Query<&Interaction, With<BackButton>>,
                  states: ResMut<NextState<GameState>>| {
                    CommonUIPlugin::handle_back_button_press(buttons, states, GameState::MainMenu);
                })
                .run_if(in_state(GameState::ServerList)),
            ),
        );
    }
}
impl ServerListPlugin {
    fn spawn_ui(mut commands: Commands) {
        println!("test");
        let a = 0.2;
        let root_container = (
            ContainerBundle::default()
                .with_width(100.0)
                .with_height(100.0)
                .with_flex_dir(FlexDirection::Column),
            ServersRoot,
        );

        let back_button = (ButtonContainer::back().with_height(10.0), BackButton);

        let server_list_root = (
            ServerListRoot,
            ContainerBundle::default()
                .with_width(100.0)
                .with_height(90.0)
                .with_color(Color::hsla(0.0, 0.65, 0.65, a)),
        );

        commands.spawn((
            root_container,
            children![
                (back_button, children![TextContainer::from_text("Back")]),
                server_list_root
            ],
        ));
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
