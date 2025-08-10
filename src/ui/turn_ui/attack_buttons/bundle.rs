use bevy::{
    color::Color,
    ecs::bundle::Bundle,
    ui::{UiRect, Val},
};

use crate::{
    consts::{ACTION_BUTTON_HOVER, ACTION_BUTTON_NORMAL, ACTION_BUTTON_PRESS},
    ui::{
        bundle::{ButtonContainer, ContainerBundle},
        component::ButtonColors,
        turn_ui::attack_buttons::component::ActionButton,
    },
};

#[derive(Bundle)]
pub struct ActionButtonBundle {
    action_button: ActionButton,
    container: ButtonContainer,
}
impl ActionButtonBundle {
    pub fn new(action_index: usize) -> Self {
        return Self {
            action_button: ActionButton::new(action_index),
            container: ButtonContainer::from_container(
                ContainerBundle::default()
                    .with_width(33.3)
                    .with_height(100.0)
                    .with_color(Color::hsla(40.0, 0.65, 0.65, 1.0))
                    .with_border(UiRect::all(Val::Px(10.0)))
                    .with_padding(UiRect::all(Val::Px(10.0))),
            )
            .with_colors(
                ButtonColors::default()
                    .with_normal(ACTION_BUTTON_NORMAL)
                    .with_hover(ACTION_BUTTON_HOVER)
                    .with_press(ACTION_BUTTON_PRESS),
            ),
        };
    }
}
