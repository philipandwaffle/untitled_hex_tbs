use std::f32::INFINITY;

use bevy::{
    app::{Plugin, Startup, Update},
    core_pipeline::core_2d::Camera2d,
    ecs::{
        bundle::Bundle,
        component::Component,
        system::{Commands, Query, Res},
    },
    input::{ButtonInput, keyboard::KeyCode},
    math::Vec3,
    render::camera::Projection,
    time::Time,
    transform::components::Transform,
};

const PAN_SPEED: f32 = 10.0;
const ZOOM_SPEED: f32 = 0.5;
const MIN_ZOOM: Option<f32> = Some(0.02);
pub struct PanningCamPlugin;
impl Plugin for PanningCamPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_systems(Startup, spawn_cam)
            .add_systems(Update, pan_cam);
    }
}

pub fn spawn_cam(mut commands: Commands) {
    commands.spawn(PanningCamBundle::default());
}

pub fn pan_cam(
    keys: Res<ButtonInput<KeyCode>>,
    time: Res<Time>,
    mut cam: Query<(&mut Transform, &mut Projection, &PanningCam)>,
) {
    if let Ok((mut trans, mut p, pc)) = cam.single_mut() {
        let dt = time.delta_secs();

        let mut dir = Vec3::ZERO;

        if let Projection::Orthographic(op) = p.as_mut() {
            let pan_modifier = op.scale.powf(-0.25);
            if keys.pressed(KeyCode::KeyW) {
                dir.y += 1.0;
            }
            if keys.pressed(KeyCode::KeyA) {
                dir.x -= 1.0;
            }
            if keys.pressed(KeyCode::KeyS) {
                dir.y -= 1.0;
            }
            if keys.pressed(KeyCode::KeyD) {
                dir.x += 1.0;
            }
            trans.translation += dir * pan_modifier * pc.panning_speed * dt;

            let mut zoom = 0.0;
            if keys.pressed(KeyCode::ArrowUp) {
                zoom -= 1.0;
            }
            if keys.pressed(KeyCode::ArrowDown) {
                zoom += 1.0;
            }
            op.scale += zoom * pc.zoom_speed * dt;
            op.scale = op.scale.clamp(
                match pc.min_zoom {
                    Some(min) => min,
                    None => f32::EPSILON,
                },
                match pc.max_zoom {
                    Some(max) => max,
                    None => INFINITY,
                },
            );
        }
    }
}

#[derive(Bundle)]
pub struct PanningCamBundle {
    camera2d: Camera2d,
    panning_cam: PanningCam,
}
impl Default for PanningCamBundle {
    fn default() -> Self {
        Self {
            camera2d: Default::default(),
            panning_cam: Default::default(),
        }
    }
}

#[derive(Component)]
pub struct PanningCam {
    max_zoom: Option<f32>,
    min_zoom: Option<f32>,
    panning_speed: f32,
    zoom_speed: f32,
}
impl Default for PanningCam {
    fn default() -> Self {
        Self {
            max_zoom: None,
            min_zoom: MIN_ZOOM,
            panning_speed: PAN_SPEED,
            zoom_speed: ZOOM_SPEED,
        }
    }
}
