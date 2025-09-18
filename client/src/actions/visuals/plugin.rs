use std::collections::HashMap;

use bevy::{
    app::{Plugin, PreUpdate, Update},
    ecs::{
        entity::Entity,
        event::EventReader,
        query::With,
        schedule::{
            Condition, IntoScheduleConfigs,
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
        events::{ActionEv, ActionEvType},
        visuals::{
            bundle::LineBundle,
            component::Line,
            resource::{UnitLines, UnitsLines},
        },
    },
    assets::handles::{Handles, MatKey},
    consts::{ATTACK_LINE_THICKNESS, MOVE_LINE_THICKNESS},
    state_machine::turn_sm::event::NextTurnEv,
};

pub struct VisualsPlugin;
impl Plugin for VisualsPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.insert_resource(UnitsLines::default())
            .add_systems(
                PreUpdate,
                Self::setup_lines.run_if(resource_added::<Groups<Unit>>),
            )
            .add_systems(
                Update,
                (Self::handle_visual_ev)
                    .run_if(resource_exists::<HexSpace>.and(resource_exists::<Groups<Unit>>))
                    .chain(),
            )
            .add_systems(Update, Self::handle_reset_turn);
    }
}
impl VisualsPlugin {
    fn setup_lines(
        mut commands: Commands,
        groups: Res<Groups<Unit>>,
        mut lines: ResMut<UnitsLines>,
    ) {
        lines.roots.clear();

        let mut roots = HashMap::new();
        for group_i in 0..groups.inner.len() {
            for unit_i in 0..groups.inner[group_i].len() {
                let unit_id = [group_i, unit_i];

                roots.insert(unit_id, UnitLines::new());
            }
        }
        lines.roots = roots;
    }

    fn handle_visual_ev(
        mut ev: EventReader<ActionEv>,
        mut commands: Commands,
        lines: Query<Entity, With<Line>>,
        player_actions: Res<PlayerActions>,
        mut units_lines: ResMut<UnitsLines>,
        groups: Res<Groups<Unit>>,
        handles: Res<Handles>,
        hex_space: Res<HexSpace>,
    ) {
        for ev in ev.read() {
            if let Some(unit_lines) = units_lines.roots.get_mut(&ev.unit_id) {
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

                        unit_lines.movement_lines.push(line_ent);
                    }
                    ActionEvType::PopMovement => {
                        if let Some(line_ent) = unit_lines.movement_lines.pop() {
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
                        unit_lines.attack_lines.insert(*id, line_ent);
                    }
                    &ActionEvType::PopAttack { id } => {
                        if let Some(line_ent) = unit_lines.attack_lines.remove(&id) {
                            if let Ok(line) = lines.get(line_ent) {
                                commands.entity(line).despawn();
                            }
                        }
                    }
                }
            }
        }
    }

    fn handle_reset_turn(
        mut commands: Commands,
        mut units_lines: ResMut<UnitsLines>,
        mut ev: EventReader<NextTurnEv>,
    ) {
        if ev.is_empty() {
            return;
        }
        ev.clear();

        for (_, unit_lines) in units_lines.roots.iter_mut() {
            while !unit_lines.movement_lines.is_empty() {
                commands
                    .entity(unit_lines.movement_lines.pop().unwrap())
                    .despawn();
            }
            for (_, ent) in unit_lines.attack_lines.iter() {
                commands.entity(*ent).despawn();
            }
            unit_lines.attack_lines.clear();
        }
    }
}
