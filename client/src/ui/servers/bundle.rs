use bevy::{ecs::bundle::Bundle, ui::FlexDirection};
use common::{
    consts::{MENU_BUTTON_COLORS, SCROLL_LINE_HEIGHT},
    ui::bundle::ButtonContainer,
};

use crate::ui::servers::component::ServerItem;

#[derive(Bundle)]
pub struct ServerItemBundle {
    server_item: ServerItem,
    container: ButtonContainer,
}
impl ServerItemBundle {
    pub fn new() -> Self {
        return Self {
            server_item: ServerItem,
            container: ButtonContainer::from_colors(MENU_BUTTON_COLORS)
                .with_height_px(SCROLL_LINE_HEIGHT)
                .with_width(100.0)
                .with_flex_dir(FlexDirection::Row),
        };
    }
}
