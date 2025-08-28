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
    state_machine::game_sm::{event::MultiplayerEv, state::GameState},
    ui::{
        main_menu::component::{MainMenuRoot, MultiplayerButton, QuitButton, SettingsButton},
        plugin::UIPlugin,
    },
};

pub struct MainMenuPlugin;
impl Plugin for MainMenuPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_systems(
            OnExit(GameState::MainMenu),
            UIPlugin::despawn_root::<MainMenuRoot>,
        )
        .add_systems(OnEnter(GameState::MainMenu), Self::spawn_ui)
        .add_systems(
            Update,
            CommonUIPlugin::handle_button_press::<MultiplayerButton, MultiplayerEv>,
        );
    }
}
impl MainMenuPlugin {
    fn spawn_ui(mut commands: Commands) {
        let a = 0.2;
        let root_container = ContainerBundle::default()
            .with_width(100.0)
            .with_height(100.0)
            .with_flex_dir(FlexDirection::Column)
            .with_align_items(AlignItems::Center)
            .with_justify_content(JustifyContent::Center);

        let mut button_container = ButtonContainer::menu_button();
        button_container.container = button_container
            .container
            .with_width(30.0)
            .with_height(15.0);

        commands.spawn((
            root_container,
            MainMenuRoot,
            children![
                (
                    button_container.clone(),
                    MultiplayerButton,
                    children![
                        TextContainer::default()
                            .with_text("Multiplayer")
                            .with_layout(TextLayout::new_with_justify(JustifyText::Center))
                    ]
                ),
                (
                    button_container.clone(),
                    SettingsButton,
                    children![
                        TextContainer::default()
                            .with_text("Settings")
                            .with_layout(TextLayout::new_with_justify(JustifyText::Center))
                    ]
                ),
                (
                    button_container,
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
