use serde::{Deserialize, Serialize};

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize, Deserialize)]
pub enum EnvType {
    None,
    Grass,
    Water,
}
impl Default for EnvType {
    fn default() -> Self {
        return Self::None;
    }
}
