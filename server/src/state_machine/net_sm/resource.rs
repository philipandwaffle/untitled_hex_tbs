use std::collections::HashMap;

use bevy::ecs::resource::Resource;

#[derive(Default, Resource)]
pub struct ClientList {
    pub inner: HashMap<u64, usize>,
}

// #[derive(Resource)]
// pub struct Client {
//     pub client_id: u64,
//     pub group_id: usize,
// }
// impl Client {
//     pub fn new(client_id: u64, group_id: usize) -> Self {
//         return Self {
//             client_id,
//             group_id,
//         };
//     }
// }
