use bevy::{ecs::component::Component, math::IVec3};

#[derive(Component)]
pub struct HexMarker {
    pub inner: IVec3,
}
impl HexMarker {
    pub fn new(pos: IVec3) -> Self {
        return Self { inner: pos };
    }
}
