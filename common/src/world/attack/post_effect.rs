use bevy::{color::Color, ecs::component::Component};
use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Component, Serialize, Deserialize)]
pub enum PostEffect {
    None,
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
