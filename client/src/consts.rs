use bevy::{
    color::{Color, Hsla},
    math::Vec3,
};
use common::world::hex_map::hex::{env::r#type::EnvType, prop::r#type::PropType};

// z ordering
pub const HEX_Z: f32 = -2.0;
pub const PROP_Z: f32 = -0.1;
pub const ENV_Z: f32 = -0.2;

pub const UNIT_Z: f32 = 0.0;
pub const STAT_Z: f32 = -0.1;
pub const LINE_Z: f32 = -0.2;

//HUD
pub const STAT_BAR_SCALE: Vec3 = Vec3::new(4.0, 0.5, 1.0);
pub const BAR_BACKGROUND_COLOR: Color = Color::hsla(0.0, 0.0, 0.0, 1.0);
pub const HP_FOREGROUND_COLOR: Color = Color::hsla(0.0, 0.65, 0.65, 1.0);
pub const AP_FOREGROUND_COLOR: Color = Color::hsla(40.0, 0.65, 0.65, 1.0);
pub const MV_FOREGROUND_COLOR: Color = Color::hsla(240.0, 0.65, 0.65, 1.0);

// Visuals
pub const MOVE_LINE_THICKNESS: f32 = 0.1;
pub const ATTACK_LINE_THICKNESS: f32 = 0.1;

// Scales
pub const HEX_SCALE: f32 = 0.95;
pub const HEX_ENV_SCALE: f32 = 0.95;
pub const UNIT_SCALE: f32 = 0.75;

// UI
pub const MAIN_MENU_BUTTON_NORMAL: Color = Color::hsla(270.0, 0.65, 0.65, 1.0);
pub const MAIN_MENU_BUTTON_HOVER: Color = Color::hsla(270.0, 0.65, 0.80, 1.0);
pub const MAIN_MENU_BUTTON_PRESS: Color = Color::hsla(270.0, 0.65, 0.65, 1.0);

pub const ATTACK_BUTTON_NORMAL: Color = Color::hsla(40.0, 0.65, 0.65, 1.0);
pub const ATTACK_BUTTON_HOVER: Color = Color::hsla(40.0, 0.65, 0.80, 1.0);
pub const ATTACK_BUTTON_PRESS: Color = Color::hsla(40.0, 0.65, 0.65, 1.0);

pub const DEQUEUE_MOVEMENT_BUTTON_NORMAL: Color = Color::hsla(240.0, 0.65, 0.65, 1.0);
pub const DEQUEUE_MOVEMENT_BUTTON_HOVER: Color = Color::hsla(240.0, 0.65, 0.80, 1.0);
pub const DEQUEUE_MOVEMENT_BUTTON_PRESS: Color = Color::hsla(240.0, 0.65, 0.65, 1.0);

pub const DEQUEUE_ATTACK_BUTTON_NORMAL: Color = Color::hsla(40.0, 0.65, 0.65, 1.0);
pub const DEQUEUE_ATTACK_BUTTON_HOVER: Color = Color::hsla(40.0, 0.65, 0.80, 1.0);
pub const DEQUEUE_ATTACK_BUTTON_PRESS: Color = Color::hsla(40.0, 0.65, 0.65, 1.0);

pub const END_TURN_BUTTON_NORMAL: Color = Color::hsla(0.0, 0.65, 0.65, 1.0);
pub const END_TURN_BUTTON_HOVER: Color = Color::hsla(0.0, 0.65, 0.80, 1.0);
pub const END_TURN_BUTTON_PRESS: Color = Color::hsla(0.0, 0.65, 0.65, 1.0);

// Path finding
pub const BLOCKING_ENV_TYPES: [EnvType; 1] = [EnvType::Water];
pub const BLOCKING_PROP_TYPES: [PropType; 1] = [PropType::Wall];

// Highlights
pub const NUM_HIGHLIGHT_LAYERS: usize = 5;
pub const HIGHLIGHT_COLORS: [Hsla; NUM_HIGHLIGHT_LAYERS] = [
    Hsla::hsl(0.0, 1.0, 1.0),   // Debug
    Hsla::hsl(0.0, 1.0, 0.5),   // Attacking
    Hsla::hsl(0.0, 1.0, 1.0),   // Hover
    Hsla::hsl(40.0, 1.0, 0.5),  // Attackable
    Hsla::hsl(235.0, 1.0, 0.5), // Traversable
];
pub const HIGHLIGHT_INTENSITIES: [f32; NUM_HIGHLIGHT_LAYERS] = [
    0.3, // Debug
    0.5, // Attacking
    0.3, // Hover
    0.4, // Attackable
    0.3, // Traversable
];

// Camera
pub const PAN_SPEED: f32 = 10.0;
pub const ZOOM_SPEED: f32 = 0.5;
pub const MIN_ZOOM: Option<f32> = Some(0.02);
pub const START_ZOOM: Option<f32> = Some(0.05);
