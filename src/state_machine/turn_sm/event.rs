use bevy::ecs::event::Event;

#[derive(Event, Debug)]
pub struct SelectUnitEv {
    pub unit: Option<[usize; 2]>,
}
impl SelectUnitEv {
    pub fn new(unit: Option<[usize; 2]>) -> Self {
        return Self { unit };
    }
}

#[derive(Event, Debug)]
pub struct SelectAttackEv {
    pub index: usize,
}
impl SelectAttackEv {
    pub fn new(index: usize) -> Self {
        return Self { index };
    }
}
