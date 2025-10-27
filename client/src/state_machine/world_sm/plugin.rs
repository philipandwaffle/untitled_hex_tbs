use std::f32::consts::PI;

use bevy::{
    app::{Plugin, Update},
    asset::Assets,
    ecs::{
        entity::Entity,
        event::{EventReader, EventWriter},
        query::With,
        schedule::IntoScheduleConfigs,
        system::{Commands, Query, Res, ResMut},
    },
    math::{
        FloatExt, Quat, Vec2,
        primitives::{Circle, Rectangle, Triangle2d},
        vec2, vec3,
    },
    render::mesh::Mesh,
    sprite::{ColorMaterial, MeshMaterial2d},
    state::{
        app::AppExtStates,
        condition::in_state,
        state::{NextState, OnEnter, OnExit},
    },
    time::Time,
    transform::components::Transform,
};
use common::{
    actions::resource::PlayersActions,
    world::{attack::post_effect::PostEffect, hex_space::HexSpace, unit::group::Groups},
};

use crate::{
    particle_effects::resource::ParticleEffectHandles,
    spawnable::Spawnable,
    state_machine::{
        plugin::SMPlugin,
        turn_sm::event::NextTurnEv,
        world_sm::{
            component::{Moving, Rotating},
            event::{ApplyPlayersActionsEv, DeadUnitEv, FinishedMoveUnitsEv, MoveUnitsEv},
            state::WorldState,
        },
    },
    world::{
        attack::{bundle::CommonAttackBundle, particle_effect::AsParticleEffect},
        unit::component::UnitRoot,
    },
};

pub struct WorldSMPlugin;
impl Plugin for WorldSMPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.init_state::<WorldState>()
            .add_event::<ApplyPlayersActionsEv>()
            .add_event::<MoveUnitsEv>()
            .add_event::<DeadUnitEv>()
            .add_event::<FinishedMoveUnitsEv>()
            .add_systems(Update, (Self::update_moving, Self::update_rotating))
            .add_systems(
                Update,
                (|ev: EventReader<ApplyPlayersActionsEv>,
                  states: ResMut<NextState<WorldState>>| {
                    SMPlugin::change_state_event(ev, states, WorldState::MoveUnits);
                })
                .run_if(in_state(WorldState::Idle)),
            )
            .add_systems(
                OnEnter(WorldState::MoveUnits),
                (Self::apply_movement_step, Self::move_units).chain(),
            )
            .add_systems(
                Update,
                Self::units_moved.run_if(in_state(WorldState::MovingUnits)),
            )
            .add_systems(OnEnter(WorldState::Attack), Self::spawn_attacks)
            .add_systems(
                Update,
                Self::despawn_attacks.run_if(in_state(WorldState::Attacking)),
            )
            .add_systems(
                OnExit(WorldState::Attacking),
                (
                    Self::apply_attacks,
                    Self::apply_effects,
                    Self::handle_dead_units,
                )
                    .chain(),
            );
    }
}
impl WorldSMPlugin {
    fn update_moving(
        mut commands: Commands,
        mut moving: Query<(Entity, &mut Transform, &mut Moving)>,
        time: Res<Time>,
    ) {
        let dt = time.delta_secs();
        for (ent, mut trans, mut m) in moving.iter_mut() {
            m.elapsed += dt;
            let progress = ((m.elapsed * m.speed) / m.from.distance(m.to)).clamp(0.0, 1.0);
            trans.translation = m.from.lerp(m.to, progress).extend(trans.translation.z);

            if progress == 1.0 {
                commands.entity(ent).remove::<Moving>();
            }
        }
    }
    fn update_rotating(
        mut commands: Commands,
        mut rotating: Query<(Entity, &mut Transform, &mut Rotating)>,
        time: Res<Time>,
    ) {
        let dt = time.delta_secs();
        for (ent, mut trans, mut r) in rotating.iter_mut() {
            r.elapsed += dt;
            let progress =
                ((r.elapsed * r.speed) / (r.z_rot_to - r.z_rot_from).abs()).clamp(0.0, 1.0);
            trans.rotation = Quat::from_rotation_z(r.z_rot_from.lerp(r.z_rot_to, progress));

            if progress == 1.0 {
                commands.entity(ent).remove::<Rotating>();
            }
        }
    }

    fn apply_movement_step(
        mut hex_space: ResMut<HexSpace>,
        mut players_actions: ResMut<PlayersActions>,
    ) {
        let mut occupied = vec![];
        hex_space.apply_movement_step(&mut players_actions.0, &mut occupied);
    }

    fn move_units(
        mut commands: Commands,
        units_q: Query<&Transform, With<UnitRoot>>,
        hex_space: Res<HexSpace>,
        unit_ents: Res<Groups<Entity>>,
        mut next_state: ResMut<NextState<WorldState>>,
    ) {
        for group_i in 0..hex_space.groups.inner.len() {
            for unit_i in 0..hex_space.groups.inner[group_i].len() {
                let unit_id = [group_i, unit_i];

                let unit = hex_space.groups.get_unit(&unit_id);
                let ent = unit_ents.get_unit(&unit_id);

                if let Ok(trans) = units_q.get(*ent) {
                    let from_pixel = trans.translation.truncate();
                    if hex_space.pixel_to_ihex(from_pixel) != unit.pos {
                        let moving =
                            Moving::new(5.0, from_pixel, hex_space.ihex_to_pixel(unit.pos));
                        commands.entity(*ent).insert(moving);
                    }
                }
            }
        }

        next_state.set(WorldState::MovingUnits);
    }

    fn units_moved(
        moving: Query<(), (With<Moving>, With<UnitRoot>)>,
        players_actions: Res<PlayersActions>,
        mut next_state: ResMut<NextState<WorldState>>,
    ) {
        if moving.iter().len() == 0 {
            if players_actions.0.iter().all(|player_action| {
                player_action
                    .actions
                    .values()
                    .all(|unit_actions| unit_actions.movements.is_empty())
            }) {
                next_state.set(WorldState::Attack);
            } else {
                next_state.set(WorldState::MoveUnits);
            }
        }
    }

    fn spawn_attacks(
        mut commands: Commands,
        players_actions: Res<PlayersActions>,
        hex_space: Res<HexSpace>,
        mut mesh: ResMut<Assets<Mesh>>,
        mut mat: ResMut<Assets<ColorMaterial>>,
        mut next_state: ResMut<NextState<WorldState>>,
    ) {
        for group_i in 0..players_actions.0.len() {
            for (unit_i, unit_actions) in players_actions.0[group_i].actions.iter() {
                let u = hex_space.groups.get_unit(&[group_i, *unit_i]);
                for (_, q_attack) in unit_actions.attacks.iter() {
                    let from = hex_space.ihex_to_pixel(u.pos);
                    let to = hex_space.ihex_to_pixel(q_attack.target);

                    q_attack
                        .attack
                        .post_effect
                        .spawn(&mut commands, (from, to, &mut mesh, &mut mat));
                }
            }
        }
        next_state.set(WorldState::Attacking);
    }

    fn despawn_attacks(
        mut commands: Commands,
        attacks: Query<(
            Entity,
            Option<&Moving>,
            Option<&Rotating>,
            &PostEffect,
            &Transform,
        )>,
        particle_handles: Res<ParticleEffectHandles>,
        mut next_state: ResMut<NextState<WorldState>>,
    ) {
        for (ent, m, r, marker, trans) in attacks.iter() {
            if m.is_none() && r.is_none() {
                commands.entity(ent).despawn();

                if let Some(bundle) = marker
                    .as_particle_effect_bundle(trans.translation.truncate(), &particle_handles)
                {
                    commands.spawn(bundle);
                }
            }
        }

        if attacks.is_empty() {
            next_state.set(WorldState::Idle);
        }
    }

    fn apply_attacks(
        mut hex_space: ResMut<HexSpace>,
        mut players_actions: ResMut<PlayersActions>,
        mut next_turn: EventWriter<NextTurnEv>,
    ) {
        hex_space.apply_attacks(&mut players_actions.0);
        hex_space.apply_hex_effects();
        next_turn.write(NextTurnEv);
    }
    fn apply_effects(mut hex_space: ResMut<HexSpace>, mut dead_unit: EventWriter<DeadUnitEv>) {
        for unit_id in hex_space.groups.apply_effects() {
            dead_unit.write(DeadUnitEv(unit_id));
        }
    }

    fn handle_dead_units(
        mut commands: Commands,
        mut units: ResMut<Groups<Entity>>,
        mut dead_units: EventReader<DeadUnitEv>,
    ) {
        for dead_unit in dead_units.read() {
            let unit_id = dead_unit.0;
            commands.entity(*units.get_unit(&unit_id)).despawn();
        }
    }
}

impl Spawnable<(Vec2, Vec2, &mut Assets<Mesh>, &mut Assets<ColorMaterial>)> for PostEffect {
    fn spawn(
        self,
        commands: &mut Commands,
        (from, to, mesh, mat): (Vec2, Vec2, &mut Assets<Mesh>, &mut Assets<ColorMaterial>),
    ) -> Entity
    where
        Self: Sized,
    {
        let dir = to - from;
        let z_rot = dir.y.atan2(dir.x);

        match self {
            PostEffect::None => todo!(),
            PostEffect::Melee { color } => {
                let arc = PI * 0.1;
                let z_rot_from = z_rot - arc;
                let z_rot_to = z_rot + arc;

                let mesh = mesh
                    .add(Triangle2d::new(
                        vec2(0.0, 0.0),
                        vec2(2.0, -0.2),
                        vec2(2.0, 0.2),
                    ))
                    .into();
                let mat = mat.add(color);
                return commands
                    .spawn((
                        CommonAttackBundle::new(self, from, z_rot_from, mesh, MeshMaterial2d(mat)),
                        Rotating::new(PI * 2.0, z_rot_from, z_rot_to),
                    ))
                    .id();
            }
            PostEffect::Explosive { color, speed, r } => {
                let mesh = mesh.add(Circle::new(r)).into();
                let mat = mat.add(color);
                return commands
                    .spawn((
                        CommonAttackBundle::new(self, from, z_rot, mesh, MeshMaterial2d(mat)),
                        Moving::new(speed, from, to),
                    ))
                    .id();
            }
            PostEffect::Gunshot {
                color,
                speed,
                thickness,
                length,
            } => {
                let mesh = mesh.add(Rectangle::new(length, thickness)).into();
                let mat = mat.add(color);

                return commands
                    .spawn((
                        CommonAttackBundle::new(
                            self,
                            from + (Quat::from_rotation_z(z_rot)
                                .mul_vec3(vec3(length * 0.5, 0.0, 0.0))
                                .truncate()),
                            z_rot,
                            mesh,
                            MeshMaterial2d(mat),
                        ),
                        Moving::new(speed, from, to),
                    ))
                    .id();
            }
        }
    }
}
