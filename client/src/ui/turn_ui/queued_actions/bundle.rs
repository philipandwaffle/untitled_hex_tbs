use bevy::{asset::uuid::Uuid, ecs::bundle::Bundle, ui::FlexDirection};
use common::{consts::SCROLL_LINE_HEIGHT, ui::bundle::ButtonContainer};

use crate::{
    consts::DEQUEUE_ATTACK_BUTTON_COLORS,
    ui::turn_ui::queued_actions::component::DequeueAttackButton,
};

#[derive(Bundle)]
pub struct DequeueAttackButtonBundle {
    dequeue_attack: DequeueAttackButton,
    container: ButtonContainer,
}
impl DequeueAttackButtonBundle {
    pub fn new(id: Uuid) -> Self {
        return Self {
            dequeue_attack: DequeueAttackButton::new(id),
            container: ButtonContainer::from_colors(DEQUEUE_ATTACK_BUTTON_COLORS)
                .with_height_px(SCROLL_LINE_HEIGHT)
                .with_width(100.0)
                .with_flex_dir(FlexDirection::Row),
        };
    }
}
