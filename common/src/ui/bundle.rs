use bevy::{
    color::Color,
    ecs::bundle::Bundle,
    render::view::Visibility,
    text::{JustifyText, TextColor, TextLayout},
    ui::{
        AlignContent, AlignItems, AlignSelf, BackgroundColor, FlexDirection, JustifyContent,
        JustifyItems, JustifySelf, Node, Overflow, UiRect, Val,
        widget::{Button, Text},
    },
    utils::default,
};

use crate::{
    consts::{MENU_BUTTON_HOVER, MENU_BUTTON_NORMAL, MENU_BUTTON_PRESS},
    ui::component::ButtonColors,
};

#[derive(Bundle, Clone)]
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

    pub fn with_align_items(mut self, align_items: AlignItems) -> Self {
        self.node.align_items = align_items;
        return self;
    }
    pub fn with_justify_items(mut self, justify_items: JustifyItems) -> Self {
        self.node.justify_items = justify_items;
        return self;
    }
    pub fn with_align_self(mut self, align_self: AlignSelf) -> Self {
        self.node.align_self = align_self;
        return self;
    }
    pub fn with_justify_self(mut self, justify_self: JustifySelf) -> Self {
        self.node.justify_self = justify_self;
        return self;
    }
    pub fn with_align_content(mut self, align_content: AlignContent) -> Self {
        self.node.align_content = align_content;
        return self;
    }
    pub fn with_justify_content(mut self, justify_content: JustifyContent) -> Self {
        self.node.justify_content = justify_content;
        return self;
    }

    pub fn with_vis(mut self, vis: Visibility) -> Self {
        self.vis = vis;
        return self;
    }
}
impl Default for ContainerBundle {
    fn default() -> Self {
        Self {
            node: Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                ..default()
            },
            color: Default::default(),
            vis: Default::default(),
        }
    }
}

#[derive(Bundle)]
pub struct TextContainer {
    text: Text,
    color: TextColor,
    layout: TextLayout,
}
impl TextContainer {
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
impl Default for TextContainer {
    fn default() -> Self {
        Self {
            text: Default::default(),
            color: Default::default(),
            layout: TextLayout::default().with_justify(JustifyText::Center),
        }
    }
}

#[derive(Bundle, Clone)]
pub struct ButtonContainer {
    container: ContainerBundle,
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

    pub fn with_container(mut self, container: ContainerBundle) -> Self {
        self.container = container;
        return self;
    }
    pub fn with_border(mut self, border: UiRect) -> Self {
        self.container = self.container.with_border(border);
        return self;
    }

    pub fn with_width(mut self, width: f32) -> Self {
        self.container = self.container.with_width(width);
        return self;
    }
    pub fn with_height(mut self, height: f32) -> Self {
        self.container = self.container.with_height(height);
        return self;
    }
    pub fn with_height_px(mut self, height: f32) -> Self {
        self.container = self.container.with_height_px(height);
        return self;
    }

    pub fn with_flex_dir(mut self, flex_dir: FlexDirection) -> Self {
        self.container = self.container.with_flex_dir(flex_dir);
        return self;
    }

    pub fn with_colors(mut self, colors: ButtonColors) -> Self {
        self.colors = colors;
        self.container.color = BackgroundColor(colors.normal);
        return self;
    }

    pub fn with_vis(mut self, vis: Visibility) -> Self {
        self.container = self.container.with_vis(vis);
        return self;
    }

    pub fn menu() -> Self {
        return Self::from_colors(
            ButtonColors::default()
                .with_normal(MENU_BUTTON_NORMAL)
                .with_hover(MENU_BUTTON_HOVER)
                .with_press(MENU_BUTTON_PRESS),
        );
    }

    pub fn from_colors(button_colors: ButtonColors) -> Self {
        return Self::default().with_colors(button_colors);
    }
}
impl Default for ButtonContainer {
    fn default() -> Self {
        Self {
            container: ContainerBundle::default().with_border(UiRect::all(Val::Px(10.0))),
            colors: ButtonColors::default(),
            button: Button,
        }
    }
}
