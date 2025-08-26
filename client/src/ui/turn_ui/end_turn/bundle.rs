use bevy::{ecs::bundle::Bundle, render::view::Visibility};
use common::ui::{
    bundle::{ButtonContainer, ContainerBundle},
    component::ButtonColors,
};

use crate::{
    consts::{END_TURN_BUTTON_HOVER, END_TURN_BUTTON_NORMAL, END_TURN_BUTTON_PRESS},
    ui::turn_ui::end_turn::component::EndTurnButton,
};

#[derive(Bundle)]
pub struct EndTurnButtonBundle {
    end_turn_button: EndTurnButton,
    container: ButtonContainer,
}
impl Default for EndTurnButtonBundle {
    fn default() -> Self {
        Self {
            end_turn_button: EndTurnButton,
            container: ButtonContainer::from_container(
                ContainerBundle::default()
                    .with_width(100.0)
                    .with_height(100.0)
                    .with_vis(Visibility::Visible),
            )
            .with_colors(
                ButtonColors::default()
                    .with_normal(END_TURN_BUTTON_NORMAL)
                    .with_hover(END_TURN_BUTTON_HOVER)
                    .with_press(END_TURN_BUTTON_PRESS),
            ),
        }
    }
}
