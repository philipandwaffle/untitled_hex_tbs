use bevy::ecs::component::Component;

#[derive(Component)]
pub struct ActionButton {
    pub index: usize,
}
impl ActionButton {
    pub fn new(index: usize) -> Self {
        return Self { index };
    }
}

#[derive(Component)]
pub struct AttackButtonsRoot;
