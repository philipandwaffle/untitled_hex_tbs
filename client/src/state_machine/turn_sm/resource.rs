use bevy::ecs::resource::Resource;

#[derive(Resource)]
pub struct TurnData {
    pub group_i: usize,
    pub unit_i: Option<usize>,
    pub attack_i: Option<usize>,
}
impl Default for TurnData {
    fn default() -> Self {
        Self {
            group_i: 0,
            unit_i: None,
            attack_i: None,
        }
    }
}
impl TurnData {
    pub fn get_unit_id(&self) -> Option<[usize; 2]> {
        if let Some(unit_i) = self.unit_i {
            return Some([self.group_i, unit_i]);
        } else {
            return None;
        }
    }
}
