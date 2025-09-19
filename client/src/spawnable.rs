use bevy::ecs::{entity::Entity, system::Commands};

pub trait Spawnable<A> {
    fn spawn(self, commands: &mut Commands, args: A) -> Entity
    where
        Self: Sized,
    {
        todo!()
    }

    // fn ref_spawn(&self, commands: &mut Commands, args: A) -> Entity {
    //     todo!()
    // }
}
