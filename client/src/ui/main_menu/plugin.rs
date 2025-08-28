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
                    MultiplayerButton,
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
