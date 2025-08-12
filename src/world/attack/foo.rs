use crate::world::attack::{applicator::Applicator, rangefinder::Rangefinder};

struct Attack {
    applicator: Box<dyn Applicator + Send + Sync>,
    rangefinder: Box<dyn Rangefinder + Send + Sync>,
}

