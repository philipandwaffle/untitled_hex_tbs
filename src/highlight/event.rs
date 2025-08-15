use bevy::ecs::event::Event;

use crate::highlight::layers::Layer;

#[derive(Event, Debug)]
pub struct ClearLayerEv {
    pub inner: Layer,
}
impl ClearLayerEv {
    pub fn new(layer: Layer) -> Self {
        return Self { inner: layer };
    }
}

#[derive(Event, Debug)]
pub struct UpdateHoverEv;

#[derive(Event, Debug, Default)]
pub struct UpdateTraversableEv;

#[derive(Event, Debug)]
pub struct UpdateAttackingEv;

#[derive(Event, Debug, Default)]
pub struct UpdateAttackableEv;
