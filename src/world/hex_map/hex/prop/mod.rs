use bevy::math::Vec3;

pub mod bundle;
pub mod component;
pub mod plugin;
pub mod r#type;

pub const WALL_POST_SCALE: Vec3 = Vec3::new(0.25, 0.25, 1.0);
pub const WALL_SEG_SCALE: Vec3 = Vec3::new(0.2, 1.0, 1.0);
