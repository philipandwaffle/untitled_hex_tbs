use bevy::ecs::message::Message;

use crate::highlight::layers::Layer;

#[derive(Message, Debug)]
pub struct ClearLayerMsg {
    pub inner: Layer,
}
impl ClearLayerMsg {
    pub fn new(layer: Layer) -> Self {
        return Self { inner: layer };
    }
}

#[derive(Message, Debug)]
pub struct UpdateHoverMsg;

#[derive(Message, Debug, Default)]
pub struct UpdateTraversableEv;

#[derive(Message, Debug)]
pub struct UpdateAttackingMsg;

#[derive(Message, Debug, Default)]
pub struct UpdateAttackableMsg;
