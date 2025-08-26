use bevy::{
    app::{Plugin, Startup},
    ecs::{
        children,
        entity::Entity,
        query::With,
        system::{Commands, Query},
    },
    prelude::SpawnRelated,
};
use common::ui::{
    bundle::{ButtonContainer, ContainerBundle, TextContainer},
    component::ButtonColors,
};

use crate::{
    consts::{START_GAME_BUTTON_HOVER, START_GAME_BUTTON_NORMAL, START_GAME_BUTTON_PRESS},
    ui::{button::component::StartGameButton, component::StartGameRoot},
};

pub struct ButtonPlugin;
impl Plugin for ButtonPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_systems(Startup, setup_buttons);
    }
}

fn setup_buttons(mut commands: Commands, root: Query<Entity, With<StartGameRoot>>) {
    if let Ok(r) = root.single() {
        if let Ok(mut c) = commands.get_entity(r) {
            c.with_child((
                StartGameButton,
                ButtonContainer::from_container(
                    ContainerBundle::default()
                        .with_height(100.0)
                        .with_width(100.0),
                )
                .with_colors(
                    ButtonColors::default()
                        .with_hover(START_GAME_BUTTON_HOVER)
                        .with_normal(START_GAME_BUTTON_NORMAL)
                        .with_press(START_GAME_BUTTON_PRESS),
                ),
                children![TextContainer::default().with_text("Start Game")],
            ));
        }
    }
}
