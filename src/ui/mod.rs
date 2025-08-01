use bevy::{
    app::{Plugin, Update},
    color::Color,
    ecs::{
        bundle::Bundle,
        component::Component,
        event::EventReader,
        system::{Query, Res},
    },
    input::{
        ButtonInput,
        keyboard::KeyCode,
        mouse::{MouseScrollUnit, MouseWheel},
    },
    picking::hover::HoverMap,
    render::view::Visibility,
    text::{TextColor, TextLayout},
    ui::{
        BackgroundColor, FlexDirection, Node, Overflow, ScrollPosition, UiRect, Val, widget::Text,
    },
    utils::default,
};

use crate::{consts::SCROLL_LINE_HEIGHT, ui::turn_ui::TurnUIPlugin};

mod turn_ui;

pub struct UIPlugin;
impl Plugin for UIPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_plugins(TurnUIPlugin)
            .add_systems(Update, update_scroll_position);
    }
}

pub fn update_scroll_position(
    mut mouse_wheel_events: EventReader<MouseWheel>,
    hover_map: Res<HoverMap>,
    mut scrolled_node_query: Query<&mut ScrollPosition>,
    keyboard_input: Res<ButtonInput<KeyCode>>,
) {
    for mouse_wheel_event in mouse_wheel_events.read() {
        let (mut dx, mut dy) = match mouse_wheel_event.unit {
            MouseScrollUnit::Line => (
                mouse_wheel_event.x * SCROLL_LINE_HEIGHT,
                mouse_wheel_event.y * SCROLL_LINE_HEIGHT,
            ),
            MouseScrollUnit::Pixel => (mouse_wheel_event.x, mouse_wheel_event.y),
        };

        if keyboard_input.pressed(KeyCode::ControlLeft)
            || keyboard_input.pressed(KeyCode::ControlRight)
        {
            std::mem::swap(&mut dx, &mut dy);
        }

        for (_pointer, pointer_map) in hover_map.iter() {
            for (entity, _hit) in pointer_map.iter() {
                if let Ok(mut scroll_position) = scrolled_node_query.get_mut(*entity) {
                    scroll_position.offset_x -= dx;
                    scroll_position.offset_y -= dy;
                }
            }
        }
    }
}

#[derive(Component, Default, Clone)]
pub struct BlockMouseClick;

#[derive(Bundle, Default, Clone)]
pub struct ContainerBundle {
    node: Node,
    color: BackgroundColor,
    vis: Visibility,
}
impl ContainerBundle {
    pub fn with_width(mut self, width: f32) -> Self {
        self.node.width = Val::Percent(width);
        return self;
    }
    pub fn with_height(mut self, height: f32) -> Self {
        self.node.height = Val::Percent(height);
        return self;
    }
    pub fn with_height_px(mut self, height: f32) -> Self {
        self.node.height = Val::Percent(height);
        return self;
    }

    pub fn with_left(mut self, left: f32) -> Self {
        self.node.left = Val::Percent(left);
        return self;
    }
    pub fn with_flex_dir(mut self, flex_dir: FlexDirection) -> Self {
        self.node.flex_direction = flex_dir;
        return self;
    }

    pub fn with_color(mut self, color: Color) -> Self {
        self.color = BackgroundColor(color);
        return self;
    }

    pub fn with_border(mut self, border: UiRect) -> Self {
        self.node.border = border;
        return self;
    }
    pub fn with_margin(mut self, margin: UiRect) -> Self {
        self.node.margin = margin;
        return self;
    }
    pub fn with_padding(mut self, padding: UiRect) -> Self {
        self.node.padding = padding;
        return self;
    }

    pub fn with_overflow(mut self, overflow: Overflow) -> Self {
        self.node.overflow = overflow;
        return self;
    }
}

#[derive(Bundle, Default)]
pub struct TextContainer {
    pub container: ContainerBundle,
    text: Text,
    color: TextColor,
    layout: TextLayout,
}
impl TextContainer {
    pub fn from_container(container: ContainerBundle) -> Self {
        return Self {
            container,
            ..default()
        };
    }

    pub fn with_text(mut self, text: &str) -> Self {
        self.text = Text::new(text);
        return self;
    }

    pub fn with_color(mut self, color: Color) -> Self {
        self.color = TextColor(color);
        return self;
    }

    pub fn with_layout(mut self, layout: TextLayout) -> Self {
        self.layout = layout;
        return self;
    }
}
