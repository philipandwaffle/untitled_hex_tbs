use bevy::ecs::resource::Resource;
use common::world::unit::unit_id::UnitId;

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
    pub fn get_unit_id(&self) -> Option<UnitId> {
        if let Some(unit_i) = self.unit_i {
            return Some(UnitId::new(self.group_i, unit_i));
        } else {
            return None;
        }
    }
}
