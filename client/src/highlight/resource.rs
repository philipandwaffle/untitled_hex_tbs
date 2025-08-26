use bevy::{color::Hsla, ecs::resource::Resource, math::IVec3};
use common::world::hex_map::hex_map::HexMap;

use crate::{consts::NUM_HIGHLIGHT_LAYERS, highlight::layers::Layer};

#[derive(Resource)]
pub struct HighlightMap<const LAYERS: usize = NUM_HIGHLIGHT_LAYERS> {
    pub map: HexMap<[bool; LAYERS]>,
    pub tints: [Hsla; LAYERS],
    pub intensities: [f32; LAYERS],
    pub needs_update: Vec<IVec3>,
}
impl<const LAYERS: usize> HighlightMap<LAYERS> {
    pub fn new(tints: [Hsla; LAYERS], intensities: [f32; LAYERS]) -> Self {
        return Self {
            map: HexMap::new(),
            tints,
            intensities,
            needs_update: vec![],
        };
    }

    pub fn get(&self, pos: &IVec3) -> Option<&[bool; LAYERS]> {
        return self.map.inner.get(pos);
    }

    pub fn get_mut(&mut self, pos: &IVec3) -> Option<&mut [bool; LAYERS]> {
        return self.map.inner.get_mut(pos);
    }

    pub fn set_highlight(&mut self, layer: Layer, value: bool, pos: IVec3) {
        if let Some(highlight) = self.get_mut(&pos) {
            highlight[layer] = value;
            self.needs_update.push(pos);
        }
    }
    pub fn clear_highlight(&mut self, layer: Layer) {
        for (hex, layers) in self.map.inner.iter_mut() {
            if layers[layer] {
                layers[layer] = false;
                self.needs_update.push(*hex);
            }
        }
    }
}
