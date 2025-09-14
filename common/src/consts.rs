use bevy::color::Color;

use crate::world::hex_map::hex::{env::r#type::EnvType, prop::r#type::PropType};

// UI
pub const MENU_BUTTON_NORMAL: Color = Color::hsla(270.0, 0.65, 0.65, 1.0);
pub const MENU_BUTTON_HOVER: Color = Color::hsla(270.0, 0.65, 0.80, 1.0);
pub const MENU_BUTTON_PRESS: Color = Color::hsla(270.0, 0.65, 0.65, 1.0);

pub const SCROLL_LINE_HEIGHT: f32 = 30.0;

pub const PROTOCOL_ID: u64 = 0;

// Path finding
pub const BLOCKING_ENV_TYPES: [EnvType; 1] = [EnvType::Water];
pub const BLOCKING_PROP_TYPES: [PropType; 1] = [PropType::Wall];
