use bevy::{
    ecs::{children, entity::Entity, system::Commands},
    math::vec3,
    prelude::SpawnRelated,
    render::view::Visibility,
    transform::components::Transform,
};

use crate::{
    assets::handles::Handles, spawnable::Spawnable,
    world::hex_map::hex::prop::bundle::WallSegBundle,
};

#[derive(Clone, Copy, PartialEq, Eq)]
pub enum PropType {
    Wall,
    Fire,
}
impl Spawnable<Handles> for PropType {
    fn spawn(self, commands: &mut Commands, args: Handles) -> Entity
    where
        Self: Sized,
    {
        let handles = args;

        let me_ent = commands
            .spawn((
                (Transform::default(), Visibility::Inherited),
                children![WallSegBundle::from_wall_seg(&handles, None)],
            ))
            .id();

        return me_ent;
    }
}
