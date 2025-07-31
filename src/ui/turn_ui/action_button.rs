use bevy::{
    color::Color,
    ecs::{bundle::Bundle, component::Component},
    ui::{UiRect, Val, widget::Button},
};

use crate::ui::ContainerBundle;

#[derive(Bundle)]
pub struct ActionButtonBundle {
    action_button: ActionButton,
    button: Button,
    container: ContainerBundle,
}
impl ActionButtonBundle {
    pub fn new(action_index: usize) -> Self {
        return Self {
            action_button: ActionButton(action_index),
            button: Button,
            container: ContainerBundle::default()
                .with_width(33.3)
                .with_height(100.0)
                .with_color(Color::hsla(40.0, 0.65, 0.65, 1.0))
                .with_border(UiRect::all(Val::Px(10.0)))
                .with_padding(UiRect::all(Val::Px(10.0))),
        };
    }
}

#[derive(Component)]
pub struct ActionButton(pub(crate) usize);
