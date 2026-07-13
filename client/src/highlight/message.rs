use bevy::ecs::message::Message;

use crate::highlight::layers::Layer;

#[derive(Message, Debug)]
pub struct ClearLayerEv {
    pub inner: Layer,
}
impl ClearLayerEv {
    pub fn new(layer: Layer) -> Self {
        return Self { inner: layer };
    }
}

#[derive(Message, Debug)]
pub struct UpdateHoverEv;

#[derive(Message, Debug, Default)]
pub struct UpdateTraversableEv;

#[derive(Message, Debug)]
pub struct UpdateAttackingEv;

#[derive(Message, Debug, Default)]
pub struct UpdateAttackableEv;
