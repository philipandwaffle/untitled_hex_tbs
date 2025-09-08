use bevy::{ecs::component::Component, math::Vec2, time::Timer};

#[derive(Component)]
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
