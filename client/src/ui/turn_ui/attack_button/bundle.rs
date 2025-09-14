use bevy::ecs::bundle::Bundle;
use common::ui::bundle::ButtonContainer;

use crate::{consts::ATTACK_BUTTON_COLORS, ui::turn_ui::attack_button::component::AttackButton};

#[derive(Bundle)]
pub struct AttackButtonBundle {
    attack_button: AttackButton,
    container: ButtonContainer,
}
impl AttackButtonBundle {
    pub fn new(action_index: usize) -> Self {
        return Self {
            attack_button: AttackButton::new(action_index),
            container: ButtonContainer::from_colors(ATTACK_BUTTON_COLORS)
                .with_width(33.3)
                .with_height(100.0),
        };
    }
}
