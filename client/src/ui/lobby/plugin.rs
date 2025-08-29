use bevy::{
    app::{Plugin, Startup, Update},
    color::Color,
    ecs::{
        children, component::Component, event::Event, schedule::IntoScheduleConfigs,
        system::Commands,
    },
    prelude::SpawnRelated,
    state::state::{OnEnter, OnExit},
    text::{JustifyText, TextLayout},
    ui::{AlignContent, AlignItems, FlexDirection, JustifyContent, UiRect, Val},
};
use common::ui::{
    bundle::{ButtonContainer, ContainerBundle, TextContainer},
    scrolling_list::{plugin::ScrollingListPlugin, system_set::SpawnScrollingList},
};

use crate::{
    state_machine::game_sm::{event::MultiplayerEv, state::GameState},
    ui::{
        lobby::component::{ClientListMarker, ClientListRoot, LobbyRoot},
        main_menu::component::{MainMenuRoot, MultiplayerButton, QuitButton, SettingsButton},
        plugin::UIPlugin,
    },
};

pub struct LobbyPlugin;
impl Plugin for LobbyPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        ScrollingListPlugin::register::<ClientListRoot, ClientListMarker, u64>(
            app,
            OnEnter(GameState::Lobby),
            "Client List",
        );

        app.add_systems(
            OnEnter(GameState::Lobby),
            Self::spawn_ui.before(SpawnScrollingList),
        )
        .add_systems(
            OnExit(GameState::Lobby),
            UIPlugin::despawn_root::<LobbyRoot>,
        );
    }
}
impl LobbyPlugin {
    fn spawn_ui(mut commands: Commands) {
        let a = 0.2;
        let root_container = ContainerBundle::default()
            .with_width(100.0)
            .with_height(100.0)
            .with_flex_dir(FlexDirection::Row);

        let right_container = ContainerBundle::default()
            .with_width(50.0)
            .with_height(100.0)
            .with_flex_dir(FlexDirection::Column);

        let client_list_root = (
            ClientListRoot,
            ContainerBundle::default()
                .with_width(50.0)
                .with_height(100.0)
                .with_color(Color::hsla(0.0, 0.65, 0.65, a)),
        );

        let buttons_root = ContainerBundle::default()
            .with_width(100.0)
            .with_height(20.0)
            .with_color(Color::hsla(90.0, 0.65, 0.65, a));

        let chat_root = ContainerBundle::default()
            .with_width(100.0)
            .with_height(80.0)
            .with_flex_dir(FlexDirection::Row)
            .with_color(Color::hsla(180.0, 0.65, 0.65, a));

        let mut button_container = ButtonContainer::menu_button();
        button_container.container = button_container
            .container
            .with_width(50.0)
            .with_height(100.0);

        commands.spawn((
            root_container,
            LobbyRoot,
            children![
                client_list_root,
                (
                    right_container,
                    children![
                        (
                            buttons_root,
                            children![
                                (
                                    button_container.clone(),
                                    children![
                                        TextContainer::default().with_text("Connect").with_layout(
                                            TextLayout::new_with_justify(JustifyText::Center)
                                        )
                                    ]
                                ),
                                (
                                    button_container,
                                    children![
                                        TextContainer::default()
                                            .with_text("Disconnect")
                                            .with_layout(TextLayout::new_with_justify(
                                                JustifyText::Center
                                            ))
                                    ]
                                )
                            ]
                        ),
                        chat_root
                    ]
                )
            ],
        ));
    }
}
