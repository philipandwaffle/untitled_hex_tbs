use bevy::ecs::component::Component;

#[derive(Component, Default)]
pub struct PropRoot;

#[derive(Component, Default)]
pub struct WallRoot;

#[derive(Component)]
pub struct WallSeg {
    inner: Option<usize>,
}
impl WallSeg {
    pub fn new(inner: Option<usize>) -> Self {
        return Self { inner };
    }
}
