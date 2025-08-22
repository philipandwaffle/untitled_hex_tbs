use std::collections::HashMap;

use bevy::{
    app::{Plugin, PostStartup, Update},
    ecs::{
        entity::Entity,
        event::EventReader,
        query::With,
        relationship::OrderedRelationshipSourceCollection,
        schedule::IntoScheduleConfigs,
        system::{Commands, Query, Res, ResMut},
    },
};

use crate::{
    actions::{
        events::{DequeueAttackEv, DequeueMovementEv, QueueAttackEv, QueueMovementEv},
        visuals::{
            bundle::LineBundle,
            component::{Line, LineRoot},
            resource::UnitLines,
        },
    },
    assets::handles::{Handles, MatKey},
    consts::{ATTACK_LINE_THICKNESS, MOVE_LINE_THICKNESS},
    world::{
        hex_map::hex_space::HexSpace,
        unit::{group::Groups, unit::Unit},
    },
};

pub struct VisualsPlugin;
impl Plugin for VisualsPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.insert_resource(UnitLines::default())
            .add_systems(PostStartup, setup_lines)
            .add_systems(
                Update,
                (
                    queue_movement,
                    dequeue_movement,
                    queue_attacks,
                    dequeue_attack,
                )
                    .chain(),
            );
    }
}

fn setup_lines(mut commands: Commands, groups: Res<Groups<Unit>>, mut lines: ResMut<UnitLines>) {
    let mut roots = HashMap::new();
    for group_i in 0..groups.inner.len() {
        for unit_i in 0..groups.inner[group_i].len() {
            let unit_id = [group_i, unit_i];

            roots.insert(unit_id, commands.spawn(LineRoot::new()).id());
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
    mut line_roots: Query<&mut LineRoot>,
    groups: Res<Groups<Unit>>,
    handles: Res<Handles>,
    hex_space: Res<HexSpace>,
    unit_lines: Res<UnitLines>,
) {
    for a in attack_events.read() {
        if let Some(line_root_ent) = unit_lines.roots.get(&a.unit_id) {
            if let Ok(mut line_root) = line_roots.get_mut(*line_root_ent) {
                let line_ent = commands
                    .spawn(LineBundle::new(
                        &handles,
                        &hex_space,
                        MatKey::Red,
                        ATTACK_LINE_THICKNESS,
                        groups.get_unit(a.unit_id).pos,
                        a.queued_attack.target,
                    ))
                    .id();
                line_root.attack_lines.push(line_ent);
            }
        }
    }
}
fn dequeue_attack(
    mut commands: Commands,
    mut dequeue_attack_ev: EventReader<DequeueAttackEv>,
    mut line_roots: Query<&mut LineRoot>,
    lines: Query<Entity, With<Line>>,
    unit_lines: Res<UnitLines>,
) {
    for m in dequeue_attack_ev.read() {
        if let Some(line_root_ent) = unit_lines.roots.get(&m.unit_id) {
            if let Ok(mut line_root) = line_roots.get_mut(*line_root_ent) {
                if let Some(line_ent) = line_root.attack_lines.remove_at(m.queued_index) {
                    if let Ok(line) = lines.get(line_ent) {
                        commands.entity(line).despawn();
                    }
                }
            }
        }
    }
}
