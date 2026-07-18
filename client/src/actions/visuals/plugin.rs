use std::collections::HashMap;

use bevy::{
    app::{Plugin, PreUpdate, Update},
    ecs::{
        entity::Entity,
        message::MessageReader,
        query::With,
        schedule::{
            IntoScheduleConfigs, SystemCondition,
            common_conditions::{resource_added, resource_exists},
        },
        system::{Commands, Query, Res, ResMut},
    },
};
use common::{
    actions::resource::PlayerActions,
    world::{
        hex_map::hex_space::HexSpace,
        unit::{group::Groups, unit::Unit},
    },
};

use crate::{
    actions::{
        message::{ActionEvType, ActionMsg},
        visuals::{
            bundle::LineBundle,
            component::{Line, LineRoot},
            resource::UnitLines,
        },
    },
    assets::handles::{Handles, MatKey},
    consts::{ATTACK_LINE_THICKNESS, MOVE_LINE_THICKNESS},
};

pub struct VisualsPlugin;
impl Plugin for VisualsPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.insert_resource(UnitLines::default())
            .add_systems(
                PreUpdate,
                setup_lines.run_if(resource_added::<Groups<Unit>>),
            )
            .add_systems(
                Update,
                (handle_visual_ev)
                    .run_if(resource_exists::<HexSpace>.and_then(resource_exists::<Groups<Unit>>))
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

fn handle_visual_ev(
    mut ev: MessageReader<ActionMsg>,
    mut commands: Commands,
    mut line_roots: Query<&mut LineRoot>,
    lines: Query<Entity, With<Line>>,
    player_actions: Res<PlayerActions>,
    unit_lines: Res<UnitLines>,
    groups: Res<Groups<Unit>>,
    handles: Res<Handles>,
    hex_space: Res<HexSpace>,
) {
    for ev in ev.read() {
        if let Some(line_root_ent) = unit_lines.roots.get(&ev.unit_id) {
            if let Ok(mut line_root) = line_roots.get_mut(*line_root_ent) {
                match &ev.ev_type {
                    ActionEvType::PushMovement { movement } => {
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
                    ActionEvType::PopMovement => {
                        if let Some(line_ent) = line_root.movement_lines.pop() {
                            if let Ok(line) = lines.get(line_ent) {
                                commands.entity(line).despawn();
                            }
                        }
                    }
                    ActionEvType::PushAttack { id, attack } => {
                        let from = if let Some(final_pos) =
                            player_actions.get_final_unit_pos(&ev.unit_id[1])
                        {
                            final_pos
                        } else {
                            groups.get_unit(&ev.unit_id).pos
                        };

                        let line_ent = commands
                            .spawn(LineBundle::new(
                                &handles,
                                &hex_space,
                                MatKey::Red,
                                ATTACK_LINE_THICKNESS,
                                from,
                                attack.target,
                            ))
                            .id();
                        line_root.attack_lines.insert(*id, line_ent);
                    }
                    &ActionEvType::PopAttack { id } => {
                        if let Some(line_ent) = line_root.attack_lines.remove(&id) {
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
