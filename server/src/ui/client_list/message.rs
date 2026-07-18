use bevy::ecs::message::Message;

#[derive(Message)]
pub struct AddClientMsg {
    pub id: u64,
}
impl AddClientMsg {
    pub fn new(id: u64) -> Self {
        return Self { id };
    }
}

#[derive(Message)]
pub struct RemoveClientMsg {
    pub id: u64,
}
impl RemoveClientMsg {
    pub fn new(id: u64) -> Self {
        return Self { id };
    }
}
