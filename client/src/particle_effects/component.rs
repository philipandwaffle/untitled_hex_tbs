use bevy::ecs::component::Component;

#[derive(Component)]
pub struct Lifetime {
    inner: f32,
}
impl Lifetime {
    pub fn new(inner: f32) -> Self {
        return Self { inner };
    }

    pub fn tick(&mut self, dt: f32) {
        return self.inner -= dt;
    }

    pub fn is_dead(&self) -> bool {
        return self.inner < 0.0;
    }
}
