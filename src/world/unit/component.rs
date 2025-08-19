use bevy::ecs::{component::Component, entity::Entity};

#[derive(Component)]
pub struct UnitMarker {
    pub hp_bar: Entity,
    pub ap_bar: Entity,
}
impl UnitMarker {
    pub fn new(hp_bar: Entity, ap_bar: Entity) -> Self {
        return Self { hp_bar, ap_bar };
    }
}
