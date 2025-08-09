use bevy::{
    app::{Plugin, PostStartup, Startup, Update},
    ecs::{
        bundle::Bundle,
        component::Component,
        entity::Entity,
        event::EventReader,
        query::With,
        resource::Resource,
        schedule::{IntoScheduleConfigs, common_conditions::resource_changed},
        system::{Commands, Query, Res, ResMut},
    },
    math::{IVec3, Quat, vec3},
    platform::collections::HashMap,
    render::{mesh::Mesh2d, view::Visibility},
    sprite::{ColorMaterial, MeshMaterial2d},
    transform::components::Transform,
};

use crate::{
    assets::handles::{Handles, MatKey, MeshKey},
    consts::{ATTACK_LINE_THICKNESS, MOVE_LINE_THICKNESS, VISUAL_Z},
    state_machine::turn_sm::TurnData,
    turn::events::{DequeueMovementEv, QueueAttackEv, QueueMovementEv},
    world::{hex_map::hex_space::HexSpace, unit::group::Groups},
};

pub struct VisualsPlugin;
impl Plugin for VisualsPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.insert_resource(UnitLines::default())
            .add_systems(PostStartup, setup_lines)
            .add_systems(
                Update,
                (queue_movement, queue_attacks, dequeue_movement).chain(),
            );
    }
}

fn setup_lines(mut commands: Commands, groups: Res<Groups>, mut lines: ResMut<UnitLines>) {
    let mut roots = HashMap::new();
    for group_i in 0..groups.inner.len() {
        for unit_i in 0..groups.inner[group_i].len() {
            let unit_id = [group_i, unit_i];

            roots.insert(
                unit_id,
                commands.spawn(LineRoot::new([group_i, unit_i])).id(),
            );
        }
    }
    lines.roots = roots;
}

fn queue_movement(
    mut commands: Commands,
    mut movement_events: EventReader<QueueMovementEv>,
    mut line_roots: Query<&mut LineRoot>,
    handles: Res<Handles>,
    hex_space: Res<HexSpace>,
    unit_lines: Res<UnitLines>,
) {
    for m in movement_events.read() {
        if let Some(line_root_ent) = unit_lines.roots.get(&m.unit_id) {
            if let Ok(mut line_root) = line_roots.get_mut(*line_root_ent) {
                let line_ent = commands
                    .spawn(LineBundle::new(
                        &handles,
                        &hex_space,
                        MatKey::SkyBlue,
                        MOVE_LINE_THICKNESS,
                        m.queued_move.from,
                        m.queued_move.to,
                    ))
                    .id();

                line_root.movement_lines.push(line_ent);
            }
        }
    }
}

fn dequeue_movement(
    mut commands: Commands,
    mut dequeue_movement_events: EventReader<DequeueMovementEv>,
    mut line_roots: Query<&mut LineRoot>,
    lines: Query<Entity, With<Line>>,
    unit_lines: Res<UnitLines>,
) {
    for m in dequeue_movement_events.read() {
        if let Some(line_root_ent) = unit_lines.roots.get(&m.unit_id) {
            if let Ok(mut line_root) = line_roots.get_mut(*line_root_ent) {
                if let Some(line_ent) = line_root.movement_lines.pop() {
                    if let Ok(line) = lines.get(line_ent) {
                        commands.entity(line).despawn();
                    }
                }
            }
        }
    }
}

fn queue_attacks(
    mut commands: Commands,
    mut attack_events: EventReader<QueueAttackEv>,
    turn_data: Res<TurnData>,
    groups: Res<Groups>,
    handles: Res<Handles>,
    hex_space: Res<HexSpace>,
    mut unit_lines: ResMut<UnitLines>,
) {
    for a in attack_events.read() {
        let unit_id = [turn_data.group_id, a.unit_i];
        let line_ent = commands
            .spawn(LineBundle::new(
                &handles,
                &hex_space,
                MatKey::Red,
                ATTACK_LINE_THICKNESS,
                groups.get_unit(unit_id).pos,
                a.queued_attack.target,
            ))
            .id();
        unit_lines.roots.insert(unit_id, line_ent);
    }
}

#[derive(Resource, Default)]
pub struct UnitLines {
    roots: HashMap<[usize; 2], Entity>,
}

#[derive(Component)]
pub struct LineRoot {
    unit_id: [usize; 2],
    trans: Transform,
    vis: Visibility,
    movement_lines: Vec<Entity>,
    attack_lines: Vec<Entity>,
}
impl LineRoot {
    pub fn new(unit_id: [usize; 2]) -> Self {
        return Self {
            unit_id: unit_id,
            trans: Transform::default(),
            vis: Visibility::Visible,
            movement_lines: vec![],
            attack_lines: vec![],
        };
    }
}

#[derive(Component)]
pub struct Line;

#[derive(Bundle)]
struct LineBundle {
    line: Line,
    trans: Transform,
    vis: Visibility,
    mesh: Mesh2d,
    mat: MeshMaterial2d<ColorMaterial>,
}
impl LineBundle {
    pub fn new(
        handles: &Handles,
        hex_space: &HexSpace,
        mat_key: MatKey,
        thickness: f32,
        from: IVec3,
        to: IVec3,
    ) -> Self {
        let from = hex_space.ihex_to_pixel(from);
        let to = hex_space.ihex_to_pixel(to);
        let dir = to - from;
        let dist = dir.length();
        let z_rot = dir.y.atan2(dir.x);
        return Self {
            line: Line,
            trans: Transform::from_translation(from.midpoint(to).extend(VISUAL_Z))
                .with_rotation(Quat::from_rotation_z(z_rot))
                .with_scale(vec3(dist, thickness, 1.0)),
            vis: Visibility::Inherited,
            mesh: Mesh2d(handles.get_mesh(MeshKey::Rectangle)),
            mat: MeshMaterial2d(handles.get_mat(mat_key)),
        };
    }
}
