use bevy::ecs::bundle::Bundle;

pub enum ListItem<B: Bundle> {
    Add(B),
}
