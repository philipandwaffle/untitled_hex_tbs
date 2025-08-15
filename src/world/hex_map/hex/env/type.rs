#[derive(Clone, Copy, PartialEq, Eq)]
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
