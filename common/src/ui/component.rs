use bevy::{color::Color, ecs::component::Component};

#[derive(Component, Default, Clone)]
pub struct BlockMouseClick;

#[derive(Component, Default, Clone, Copy)]
pub struct ButtonColors {
    pub normal: Color,
    pub hover: Color,
    pub press: Color,
}
impl ButtonColors {
    pub const fn new(normal: Color, hover: Color, press: Color) -> Self {
        return Self {
            normal,
            hover,
            press,
        };
    }

    pub fn with_normal(mut self, normal: Color) -> Self {
        self.normal = normal;
        return self;
    }

    pub fn with_hover(mut self, hover: Color) -> Self {
        self.hover = hover;
        return self;
    }

    pub fn with_press(mut self, press: Color) -> Self {
        self.press = press;
        return self;
    }
}
