use bevy::{
    app::{Plugin, Update},
    ecs::{children, system::Commands},
    prelude::SpawnRelated,
    state::state::{OnEnter, OnExit},
    ui::FlexDirection,
};
use common::ui::{
    bundle::{ButtonContainer, ContainerBundle, TextContainer},
    plugin::CommonUIPlugin,
};

use crate::{
    state_machine::game_sm::{
        message::{MultiplayerMsg, SinglePlayerSetupMsg},
        state::GameState,
    },
    ui::{
        main_menu::component::{
            MainMenuRoot, MultiplayerButton, QuitButton, SettingsButton, SinglePlayerButton,
        },
        plugin::UIPlugin,
    },
};

pub struct SinglePlayerPlugin;
impl Plugin for SinglePlayerPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_systems(
            OnExit(GameState::SinglePlayerSetup),
            UIPlugin::despawn_root::<MainMenuRoot>,
        )
        .add_systems(OnEnter(GameState::SinglePlayerSetup), Self::spawn_ui)
        .add_systems(
            Update,
            (
                CommonUIPlugin::handle_button_press::<MultiplayerButton, MultiplayerMsg>,
                CommonUIPlugin::handle_button_press::<SinglePlayerButton, SinglePlayerSetupMsg>,
            ),
        );
    }
}
impl SinglePlayerPlugin {
    fn spawn_ui(mut commands: Commands) {
        let root_container = ContainerBundle::default()
            .with_width(100.0)
            .with_height(100.0)
            .with_flex_dir(FlexDirection::Column);

        let button_container = ButtonContainer::menu().with_width(30.0).with_height(15.0);

        commands.spawn((
            root_container,
            MainMenuRoot,
            children![
                (
                    button_container.clone(),
                    SinglePlayerButton,
                    children![TextContainer::default().with_text("Single Player")]
                ),
                (
                    button_container.clone(),
                    MultiplayerButton,
                    children![TextContainer::default().with_text("Multi-player")]
                ),
                (
                    button_container.clone(),
                    SettingsButton,
                    children![TextContainer::default().with_text("Settings")]
                ),
                (
                    button_container,
                    QuitButton,
                    children![TextContainer::default().with_text("Quit")]
                )
            ],
        ));
    }
}
