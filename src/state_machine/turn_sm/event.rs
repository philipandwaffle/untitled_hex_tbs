use bevy::ecs::event::Event;

#[derive(Event, Debug)]
pub struct SelectUnitEv(pub Option<[usize; 2]>);

#[derive(Event, Debug)]
pub struct SelectAttackEv(pub usize);
