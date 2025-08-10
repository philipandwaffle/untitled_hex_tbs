use bevy::ecs::component::Component;

#[derive(Component)]
pub struct AttackButton {
    pub index: usize,
}
impl AttackButton {
    pub fn new(index: usize) -> Self {
        return Self { index };
    }
}

#[derive(Component)]
pub struct AttackButtonsRoot;
