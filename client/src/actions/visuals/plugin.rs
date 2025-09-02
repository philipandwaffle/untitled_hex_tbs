use std::collections::HashMap;

use bevy::{
    app::{Plugin, PostStartup, PreUpdate, Update},
    ecs::{
        entity::Entity,
        event::EventReader,
        query::With,
        relationship::OrderedRelationshipSourceCollection,
        schedule::{
            Condition, IntoScheduleConfigs,
            common_conditions::{resource_added, resource_exists},
        },
        system::{Commands, Query, Res, ResMut},
    },
};
use common::world::{
    hex_map::hex_space::HexSpace,
    unit::{group::Groups, unit::Unit},
};

use crate::{
    actions::visuals::{
        bundle::LineBundle,
        component::{Line, LineRoot},
        event::{VisualEv, VisualEvType},
        resource::UnitLines,
    },
    assets::handles::{Handles, MatKey},
    consts::{ATTACK_LINE_THICKNESS, MOVE_LINE_THICKNESS},
};

pub struct VisualsPlugin;
impl Plugin for VisualsPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_event::<VisualEv>()
            .insert_resource(UnitLines::default())
            .add_systems(
                PreUpdate,
                setup_lines.run_if(resource_added::<Groups<Unit>>),
            )
            .add_systems(
                Update,
                (
                    handle_visual_ev
                    // queue_movement,
                    // dequeue_movement,
                    // queue_attacks,
                    // dequeue_attack,
                )
                    .run_if(resource_exists::<HexSpace>.and(resource_exists::<Groups<Unit>>))
                    .chain(),
            );
    }
}

fn setup_lines(mut commands: Commands, groups: Res<Groups<Unit>>, mut lines: ResMut<UnitLines>) {
    lines.roots.clear();

    let mut roots = HashMap::new();
    for group_i in 0..groups.inner.len() {
        for unit_i in 0..groups.inner[group_i].len() {
            let unit_id = [group_i, unit_i];

            roots.insert(unit_id, commands.spawn(LineRoot::new()).id());
        }
    }
    lines.roots = roots;
}

// fn queue_movement(
//     mut commands: Commands,
//     mut movement_events: EventReader<QueueMovementEv>,
//     mut line_roots: Query<&mut LineRoot>,
//     handles: Res<Handles>,
//     hex_space: Res<HexSpace>,
//     unit_lines: Res<UnitLines>,
// ) {
//     for m in movement_events.read() {
//         if let Some(line_root_ent) = unit_lines.roots.get(&m.unit_i) {
//             if let Ok(mut line_root) = line_roots.get_mut(*line_root_ent) {
//                 let line_ent = commands
//                     .spawn(LineBundle::new(
//                         &handles,
//                         &hex_space,
//                         MatKey::SkyBlue,
//                         MOVE_LINE_THICKNESS,
//                         m.queued_move.from,
//                         m.queued_move.to,
//                     ))
//                     .id();

//                 line_root.movement_lines.push(line_ent);
//             }
//         }
//     }
// }

// fn dequeue_movement(
//     mut commands: Commands,
//     mut dequeue_movement_events: EventReader<DequeueMovementEv>,
//     mut line_roots: Query<&mut LineRoot>,
//     lines: Query<Entity, With<Line>>,
//     unit_lines: Res<UnitLines>,
// ) {
//     for m in dequeue_movement_events.read() {
//         if let Some(line_root_ent) = unit_lines.roots.get(&m.unit_i) {
//             if let Ok(mut line_root) = line_roots.get_mut(*line_root_ent) {
//                 if let Some(line_ent) = line_root.movement_lines.pop() {
//                     if let Ok(line) = lines.get(line_ent) {
//                         commands.entity(line).despawn();
//                     }
//                 }
//             }
//         }
//     }
// }

// fn queue_attacks(
//     mut commands: Commands,
//     mut attack_events: EventReader<QueueAttackEv>,
//     mut line_roots: Query<&mut LineRoot>,
//     groups: Res<Groups<Unit>>,
//     handles: Res<Handles>,
//     hex_space: Res<HexSpace>,
//     unit_lines: Res<UnitLines>,
// ) {
//     for a in attack_events.read() {
//         if let Some(line_root_ent) = unit_lines.roots.get(&a.unit_i) {
//             if let Ok(mut line_root) = line_roots.get_mut(*line_root_ent) {
//                 let line_ent = commands
//                     .spawn(LineBundle::new(
//                         &handles,
//                         &hex_space,
//                         MatKey::Red,
//                         ATTACK_LINE_THICKNESS,
//                         groups.get_unit(&a.unit_i).pos,
//                         a.queued_attack.target,
//                     ))
//                     .id();
//                 line_root.attack_lines.push(line_ent);
//             }
//         }
//     }
// }
// fn dequeue_attack(
//     mut commands: Commands,
//     mut dequeue_attack_ev: EventReader<DequeueAttackEv>,
//     mut line_roots: Query<&mut LineRoot>,
//     lines: Query<Entity, With<Line>>,
//     unit_lines: Res<UnitLines>,
// ) {
//     for m in dequeue_attack_ev.read() {
//         if let Some(line_root_ent) = unit_lines.roots.get(&m.unit_i) {
//             if let Ok(mut line_root) = line_roots.get_mut(*line_root_ent) {
//                 if let Some(line_ent) = line_root.attack_lines.remove_at(m.queued_index) {
//                     if let Ok(line) = lines.get(line_ent) {
//                         commands.entity(line).despawn();
//                     }
//                 }
//             }
//         }
//     }
// }

fn handle_visual_ev(
    mut ev: EventReader<VisualEv>,
    mut commands: Commands,
    mut line_roots: Query<&mut LineRoot>,
    lines: Query<Entity, With<Line>>,
    unit_lines: Res<UnitLines>,
    groups: Res<Groups<Unit>>,
    handles: Res<Handles>,
    hex_space: Res<HexSpace>,
) {
    for ev in ev.read() {
        if let Some(line_root_ent) = unit_lines.roots.get(&ev.unit_id) {
            if let Ok(mut line_root) = line_roots.get_mut(*line_root_ent) {
                match &ev.ev_type {
                    VisualEvType::PushMovement { movement } => {
                        let line_ent = commands
                            .spawn(LineBundle::new(
                                &handles,
                                &hex_space,
                                MatKey::SkyBlue,
                                MOVE_LINE_THICKNESS,
                                movement.from,
                                movement.to,
                            ))
                            .id();

                        line_root.movement_lines.push(line_ent);
                    }
                    VisualEvType::PopMovement => {
                        if let Some(line_ent) = line_root.movement_lines.pop() {
                            if let Ok(line) = lines.get(line_ent) {
                                commands.entity(line).despawn();
                            }
                        }
                    }
                    VisualEvType::PushAttack { attack } => {
                        let line_ent = commands
                            .spawn(LineBundle::new(
                                &handles,
                                &hex_space,
                                MatKey::Red,
                                ATTACK_LINE_THICKNESS,
                                groups.get_unit(&ev.unit_id).pos,
                                attack.target,
                            ))
                            .id();
                        line_root.attack_lines.push(line_ent);
                    }
                    VisualEvType::PopAttack { attack_i } => {
                        if let Some(line_ent) = line_root.attack_lines.remove_at(*attack_i) {
                            if let Ok(line) = lines.get(line_ent) {
                                commands.entity(line).despawn();
                            }
                        }
                    }
                }
            }
        }
    }
}
