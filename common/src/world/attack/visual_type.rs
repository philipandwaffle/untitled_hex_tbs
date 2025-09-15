use bevy::color::Color;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Serialize, Deserialize)]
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
        width: f32,
        height: f32,
    },
}
