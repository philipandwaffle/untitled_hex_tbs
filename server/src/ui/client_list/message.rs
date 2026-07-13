use bevy::ecs::message::Message;

#[derive(Message)]
pub struct AddClientEv {
    pub id: u64,
}
impl AddClientEv {
    pub fn new(id: u64) -> Self {
        return Self { id };
    }
}

#[derive(Message)]
pub struct RemoveClientEv {
    pub id: u64,
}
impl RemoveClientEv {
    pub fn new(id: u64) -> Self {
        return Self { id };
    }
}
