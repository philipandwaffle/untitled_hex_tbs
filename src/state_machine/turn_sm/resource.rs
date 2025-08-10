use bevy::ecs::resource::Resource;

#[derive(Resource)]
pub struct TurnData {
    pub group_id: usize,
    pub unit: Option<[usize; 2]>,
    pub attack: Option<usize>,
}
impl Default for TurnData {
    fn default() -> Self {
        Self {
            group_id: 0,
            unit: None,
            attack: None,
        }
    }
}
