use bevy::ecs::bundle::Bundle;
use common::{
    consts::SCROLL_LINE_HEIGHT,
    ui::{
        bundle::{ButtonContainer, ContainerBundle},
        component::ButtonColors,
    },
};

use crate::{
    consts::{CLIENT_BUTTON_HOVER, CLIENT_BUTTON_NORMAL, CLIENT_BUTTON_PRESS},
    ui::client_list::component::ClientMarker,
};

#[derive(Bundle)]
pub struct ClientBundle {
    pub marker: ClientMarker,
    pub container: ButtonContainer,
}
impl ClientBundle {
    pub fn new(id: u64) -> Self {
        return Self {
            marker: ClientMarker::new(id),
            container: ButtonContainer::from_container(
                ContainerBundle::default()
                    .with_width(100.0)
                    .with_height_px(SCROLL_LINE_HEIGHT),
            )
            .with_colors(
                ButtonColors::default()
                    .with_normal(CLIENT_BUTTON_NORMAL)
                    .with_hover(CLIENT_BUTTON_HOVER)
                    .with_press(CLIENT_BUTTON_PRESS),
            ),
        };
    }
}
