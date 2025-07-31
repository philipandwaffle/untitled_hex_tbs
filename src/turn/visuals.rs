use bevy::{
    app::{Plugin, Startup, Update},
    ecs::{
        bundle::Bundle,
        component::Component,
        entity::Entity,
        event::EventReader,
        resource::Resource,
        schedule::{IntoScheduleConfigs, common_conditions::resource_changed},
        system::{Commands, Res, ResMut},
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
    turn::{
        events::{QueueAttackEv, QueueMovementEv},
        turn::Turns,
    },
    world::{hex_map::hex_space::HexSpace, unit::group::Groups},
};

pub struct VisualsPlugin;
impl Plugin for VisualsPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.insert_resource(UnitLines::default())
            .add_systems(Startup, setup_lines)
            .add_systems(
                Update,
                (queue_movement, queue_attacks).run_if(resource_changed::<Turns>),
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
    turn_data: Res<TurnData>,
    handles: Res<Handles>,
    hex_space: Res<HexSpace>,
    mut unit_lines: ResMut<UnitLines>,
) {
    for m in movement_events.read() {
        println!("queue movement");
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
        unit_lines
            .roots
            .insert([turn_data.group_id, m.unit_i], line_ent);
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
                groups.get_unit(unit_id).pos_hex,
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

#[derive(Bundle)]
pub struct LineBundle {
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
            trans: Transform::from_translation(from.midpoint(to).extend(VISUAL_Z))
                .with_rotation(Quat::from_rotation_z(z_rot))
                .with_scale(vec3(dist, thickness, 1.0)),
            vis: Visibility::Inherited,
            mesh: Mesh2d(handles.get_mesh(MeshKey::Rectangle)),
            mat: MeshMaterial2d(handles.get_mat(mat_key)),
        };
    }
}
