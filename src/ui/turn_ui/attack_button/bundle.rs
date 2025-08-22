use bevy::{
    color::Color,
    ecs::bundle::Bundle,
    ui::{UiRect, Val},
};

use crate::{
    consts::{ATTACK_BUTTON_HOVER, ATTACK_BUTTON_NORMAL, ATTACK_BUTTON_PRESS},
    ui::{
        bundle::{ButtonContainer, ContainerBundle},
        component::ButtonColors,
        turn_ui::attack_button::component::AttackButton,
    },
};

#[derive(Bundle)]
pub struct AttackButtonBundle {
    attack_button: AttackButton,
    container: ButtonContainer,
}
impl AttackButtonBundle {
    pub fn new(action_index: usize) -> Self {
        return Self {
            attack_button: AttackButton::new(action_index),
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
                    .with_normal(ATTACK_BUTTON_NORMAL)
                    .with_hover(ATTACK_BUTTON_HOVER)
                    .with_press(ATTACK_BUTTON_PRESS),
            ),
        };
    }
}
