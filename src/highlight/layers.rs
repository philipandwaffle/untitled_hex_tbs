use std::ops::{Index, IndexMut};

#[derive(Clone, Copy, Debug)]
pub enum Layer {
    Debug,
    Hover,
    Attacking,
    Attackable,
    Traversable,
}

impl<T> Index<Layer> for [T] {
    type Output = T;
    fn index(&self, index: Layer) -> &Self::Output {
        match index {
            Layer::Debug => &self[0],
            Layer::Hover => &self[1],
            Layer::Attacking => &self[2],
            Layer::Attackable => &self[3],
            Layer::Traversable => &self[4],
        }
    }
}
impl<T> IndexMut<Layer> for [T] {
    fn index_mut(&mut self, index: Layer) -> &mut Self::Output {
        match index {
            Layer::Debug => &mut self[0],
            Layer::Hover => &mut self[1],
            Layer::Attacking => &mut self[2],
            Layer::Attackable => &mut self[3],
            Layer::Traversable => &mut self[4],
        }
    }
}
