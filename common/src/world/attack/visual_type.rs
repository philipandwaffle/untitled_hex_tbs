use bevy::color::Color;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum VisualType {
    Melee {
        color: Color,
    },
    Circle {
        color: Color,
        r: f32,
    },
    Line {
        color: Color,
        thickness: f32,
        length: f32,
    },
}
