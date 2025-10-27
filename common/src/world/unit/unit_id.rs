use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, Serialize, Deserialize, PartialEq, Eq, Hash)]
pub struct UnitId {
    pub team_i: usize,
    pub unit_i: usize,
}
impl UnitId {
    pub fn new(team_i: usize, unit_i: usize) -> Self {
        return Self { team_i, unit_i };
    }
}
