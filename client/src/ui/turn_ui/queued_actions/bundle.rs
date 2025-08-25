use bevy::{ecs::bundle::Bundle, ui::FlexDirection};
use common::{
    consts::SCROLL_LINE_HEIGHT,
    ui::{
        bundle::{ButtonContainer, ContainerBundle},
        component::ButtonColors,
    },
};

use crate::{
    consts::{
        DEQUEUE_ATTACK_BUTTON_HOVER, DEQUEUE_ATTACK_BUTTON_NORMAL, DEQUEUE_ATTACK_BUTTON_PRESS,
        DEQUEUE_MOVEMENT_BUTTON_HOVER, DEQUEUE_MOVEMENT_BUTTON_NORMAL,
        DEQUEUE_MOVEMENT_BUTTON_PRESS,
    },
    ui::turn_ui::queued_actions::component::{DequeueAttackButton, DequeueMovementButton},
};

#[derive(Bundle)]
pub struct DequeueMovementButtonBundle {
    dequeue_movement: DequeueMovementButton,
    container: ButtonContainer,
}
impl Default for DequeueMovementButtonBundle {
    fn default() -> Self {
        Self {
            dequeue_movement: DequeueMovementButton,
            container: ButtonContainer::from_container(
                ContainerBundle::default()
                    .with_height_px(SCROLL_LINE_HEIGHT)
                    .with_width(100.0),
            )
            .with_colors(
                ButtonColors::default()
                    .with_normal(DEQUEUE_MOVEMENT_BUTTON_NORMAL)
                    .with_hover(DEQUEUE_MOVEMENT_BUTTON_HOVER)
                    .with_press(DEQUEUE_MOVEMENT_BUTTON_PRESS),
            ),
        }
    }
}

#[derive(Bundle)]
pub struct DequeueAttackButtonBundle {
    dequeue_attack: DequeueAttackButton,
    container: ButtonContainer,
}
impl DequeueAttackButtonBundle {
    pub fn new(index: usize) -> Self {
        return Self {
            dequeue_attack: DequeueAttackButton::new(index),
            container: ButtonContainer::from_container(
                ContainerBundle::default()
                    .with_height_px(SCROLL_LINE_HEIGHT)
                    .with_width(100.0)
                    .with_flex_dir(FlexDirection::Row),
            )
            .with_colors(
                ButtonColors::default()
                    .with_normal(DEQUEUE_ATTACK_BUTTON_NORMAL)
                    .with_hover(DEQUEUE_ATTACK_BUTTON_HOVER)
                    .with_press(DEQUEUE_ATTACK_BUTTON_PRESS),
            ),
        };
    }
}
