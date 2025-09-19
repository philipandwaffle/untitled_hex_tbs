use bevy::{ecs::component::Component, math::Vec2};

#[derive(Debug, Component)]
pub struct Moving {
    pub elapsed: f32,
    pub speed: f32,
    pub from: Vec2,
    pub to: Vec2,
}
impl Moving {
    pub fn new(speed: f32, from: Vec2, to: Vec2) -> Self {
        return Self {
            elapsed: 0.0,
            speed,
            from,
            to,
        };
    }
}

#[derive(Debug, Component)]
pub struct Rotating {
    pub elapsed: f32,
    pub speed: f32,
    pub z_rot_from: f32,
    pub z_rot_to: f32,
}
impl Rotating {
    pub fn new(speed: f32, z_rot_from: f32, z_rot_to: f32) -> Self {
        return Self {
            elapsed: 0.0,
            speed,
            z_rot_from,
            z_rot_to,
        };
    }
}
