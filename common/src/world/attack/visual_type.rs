use bevy::color::Color;
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize)]
pub enum VisualType {
    Melee {
        color: Color,
    },
    Explosive {
        color: Color,
        speed: f32,
        r: f32,
    },
    Gunshot {
        color: Color,
        speed: f32,
        thickness: f32,
        length: f32,
    },
}
