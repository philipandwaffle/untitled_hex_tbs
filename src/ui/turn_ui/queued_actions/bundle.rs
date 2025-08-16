use bevy::{
    ecs::{bundle::Bundle, children, entity::Entity, system::Commands},
    ui::FlexDirection,
};

use crate::{
    consts::{
        DEQUEUE_MOVEMENT_BUTTON_HOVER, DEQUEUE_MOVEMENT_BUTTON_NORMAL,
        DEQUEUE_MOVEMENT_BUTTON_PRESS, SCROLL_LINE_HEIGHT,
    },
    spawnable::Spawnable,
    ui::{
        bundle::{ButtonContainer, ContainerBundle, TextContainer},
        component::ButtonColors,
        turn_ui::queued_actions::component::{
            DequeueAttackButton, DequeueMovementButton, QueuedAttack,
        },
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

#[derive(Bundle)]
pub struct QueuedAttackBundle {
    queued_attack: QueuedAttack,
    container: ContainerBundle,
}
impl QueuedAttackBundle {
    pub fn with_attack_index(mut self, index: usize) -> Self {
        self.queued_attack.index = index;
        return self;
    }
}
impl Default for QueuedAttackBundle {
    fn default() -> Self {
        Self {
            queued_attack: Default::default(),
            container: ContainerBundle::default().with_flex_dir(FlexDirection::Row),
        }
    }
}

#[derive(Bundle)]
pub struct DequeueAttackButtonBundle {
    dequeue_attack: DequeueAttackButton,
    container: ButtonContainer,
}
impl Default for DequeueAttackButtonBundle {
    fn default() -> Self {
        Self {
            dequeue_attack: DequeueAttackButton,
            container: ButtonContainer::from_container(
                ContainerBundle::default()
                    .with_height_px(SCROLL_LINE_HEIGHT)
                    .with_width(40.0),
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
