use bevy::color::Color;

use crate::world::hex_map::hex::{EnvType, PropType};

// z ordering
pub const HEX_Z: f32 = -0.2;
pub const VISUAL_Z: f32 = -0.1;
pub const UNIT_Z: f32 = 0.0;

// Visuals
pub const MOVE_LINE_THICKNESS: f32 = 0.1;
pub const ATTACK_LINE_THICKNESS: f32 = 0.1;

// Scales
pub const HEX_SCALE: f32 = 0.95;
pub const UNIT_SCALE: f32 = 0.75;

// UI
pub const SCROLL_LINE_HEIGHT: f32 = 20.0;
pub const ACTION_BUTTON_NORMAL_COLOR: Color = Color::hsla(40.0, 0.65, 0.65, 1.0);
pub const ACTION_BUTTON_HOVER_COLOR: Color = Color::hsla(40.0, 0.65, 0.80, 1.0);
pub const ACTION_BUTTON_PRESS_COLOR: Color = Color::hsla(40.0, 0.65, 0.65, 1.0);

// Path finding
pub const BLOCKING_ENV_TYPES: [EnvType; 1] = [EnvType::Water];
pub const BLOCKING_PROP_TYPES: [PropType; 1] = [PropType::Wall];
