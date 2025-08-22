use bevy::{
    color::Color,
    ecs::bundle::Bundle,
    render::view::Visibility,
    text::{TextColor, TextLayout},
    ui::{
        BackgroundColor, FlexDirection, Node, Overflow, UiRect, Val,
        widget::{Button, Text},
    },
    utils::default,
};

use crate::ui::component::ButtonColors;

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
        self.node.height = Val::Px(height);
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

    pub fn with_vis(mut self, vis: Visibility) -> Self {
        self.vis = vis;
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

#[derive(Bundle, Default)]
pub struct ButtonContainer {
    pub container: ContainerBundle,
    colors: ButtonColors,
    button: Button,
}
impl ButtonContainer {
    pub fn from_container(container: ContainerBundle) -> Self {
        return Self {
            container,
            ..default()
        };
    }

    pub fn with_colors(mut self, colors: ButtonColors) -> Self {
        self.colors = colors;
        self.container.color = BackgroundColor(colors.normal);
        return self;
    }
}
