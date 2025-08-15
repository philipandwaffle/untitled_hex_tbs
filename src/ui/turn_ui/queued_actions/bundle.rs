use bevy::ecs::bundle::Bundle;

use crate::{
    consts::{
        DEQUEUE_MOVEMENT_BUTTON_HOVER, DEQUEUE_MOVEMENT_BUTTON_NORMAL,
        DEQUEUE_MOVEMENT_BUTTON_PRESS, SCROLL_LINE_HEIGHT,
    },
    ui::{
        bundle::{ButtonContainer, ContainerBundle},
        component::ButtonColors,
        turn_ui::queued_actions::component::DequeueMovementButton,
    },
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
