use bevy::{
    app::{Plugin, Startup, Update},
    ecs::{children, component::Component, event::Event, system::Commands},
    prelude::SpawnRelated,
    state::state::{OnEnter, OnExit},
    text::{JustifyText, TextLayout},
    ui::{AlignContent, AlignItems, FlexDirection, JustifyContent, UiRect, Val},
};
use common::ui::{
    bundle::{ButtonContainer, ContainerBundle, TextContainer},
    component::ButtonColors,
    plugin::CommonUIPlugin,
};

use crate::{
    consts::{MAIN_MENU_BUTTON_HOVER, MAIN_MENU_BUTTON_NORMAL, MAIN_MENU_BUTTON_PRESS},
    state_machine::game_sm::{event::MultiplayerEv, state::GameState},
    ui::{
        lobby::component::LobbyRoot,
        main_menu::component::{MainMenuRoot, MultiplayerButton, QuitButton, SettingsButton},
        plugin::UIPlugin,
    },
};

pub struct LobbyPlugin;
impl Plugin for LobbyPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_systems(OnEnter(GameState::Lobby), Self::spawn_ui)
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

        let client_list_root = ContainerBundle::default()
            .with_width(50.0)
            .with_height(100.0)
            .with_flex_dir(FlexDirection::Row);

        let button_container = ContainerBundle::default()
            .with_width(30.0)
            .with_height(15.0)
            .with_border(UiRect::all(Val::Px(10.0)))
            .with_flex_dir(FlexDirection::Column)
            .with_justify_content(JustifyContent::Center);

        let button_colors = ButtonColors::default()
            .with_normal(MAIN_MENU_BUTTON_NORMAL)
            .with_hover(MAIN_MENU_BUTTON_HOVER)
            .with_press(MAIN_MENU_BUTTON_PRESS);

        commands.spawn((
            root_container,
            MainMenuRoot,
            children![
                (
                    ButtonContainer::from_container(button_container.clone())
                        .with_colors(button_colors),
                    LobbyRoot,
                    children![
                        TextContainer::default()
                            .with_text("Multiplayer")
                            .with_layout(TextLayout::new_with_justify(JustifyText::Center))
                    ]
                ),
                (
                    ButtonContainer::from_container(button_container.clone())
                        .with_colors(button_colors),
                    SettingsButton,
                    children![
                        TextContainer::default()
                            .with_text("Settings")
                            .with_layout(TextLayout::new_with_justify(JustifyText::Center))
                    ]
                ),
                (
                    ButtonContainer::from_container(button_container).with_colors(button_colors),
                    QuitButton,
                    children![
                        TextContainer::default()
                            .with_text("Quit")
                            .with_layout(TextLayout::new_with_justify(JustifyText::Center))
                    ]
                )
            ],
        ));
    }
}
