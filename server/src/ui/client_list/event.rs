use bevy::ecs::event::Event;

#[derive(Event)]
pub struct AddClientEv {
    pub id: u64,
}
impl AddClientEv {
    pub fn new(id: u64) -> Self {
        return Self { id };
    }
}

#[derive(Event)]
pub struct RemoveClientEv {
    pub id: u64,
}
impl RemoveClientEv {
    pub fn new(id: u64) -> Self {
        return Self { id };
    }
}
