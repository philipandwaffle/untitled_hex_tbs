use bevy::color::Color;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum VisualType {
    Melee {
        color: Color,
    },
    Circle {
        color: Color,
        speed: f32,
        r: f32,
    },
    Line {
        color: Color,
        speed: f32,
        thickness: f32,
        length: f32,
    },
}
