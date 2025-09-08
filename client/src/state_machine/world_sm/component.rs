use bevy::{ecs::component::Component, math::Vec2, time::Timer};

#[derive(Component)]
pub struct Moving {
    pub timer: Timer,
    pub speed: f32,
    pub from: Vec2,
    pub to: Vec2,
}
impl Moving {
    pub fn new(speed: f32, from: Vec2, to: Vec2) -> Self {
        return Self {
            timer: Timer::default(),
            speed,
            from,
            to,
        };
    }
}
