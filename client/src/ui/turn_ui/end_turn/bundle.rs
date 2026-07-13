use bevy::{camera::visibility::Visibility, ecs::bundle::Bundle};
use common::ui::bundle::ButtonContainer;

use crate::{consts::END_TURN_BUTTON_COLORS, ui::turn_ui::end_turn::component::EndTurnButton};

#[derive(Bundle)]
pub struct EndTurnButtonBundle {
    end_turn_button: EndTurnButton,
    container: ButtonContainer,
}
impl Default for EndTurnButtonBundle {
    fn default() -> Self {
        Self {
            end_turn_button: EndTurnButton,
            container: ButtonContainer::from_colors(END_TURN_BUTTON_COLORS)
                .with_width(100.0)
                .with_height(100.0)
                .with_vis(Visibility::Visible),
        }
    }
}
