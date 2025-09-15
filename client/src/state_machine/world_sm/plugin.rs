use bevy::{
    app::{Plugin, Update},
    ecs::{
        entity::{Entity, UniqueEntitySlice},
        event::EventReader,
        query::With,
        schedule::IntoScheduleConfigs,
        system::{Commands, Query, Res, ResMut},
    },
    state::{
        app::AppExtStates,
        condition::in_state,
        state::{NextState, OnEnter},
    },
    time::Time,
    transform::components::Transform,
};
use common::{
    actions::resource::PlayersActions,
    world::{
        Apply,
        hex_map::hex_space::HexSpace,
        unit::{group::Groups, unit::Unit},
    },
};

use crate::{
    consts::UNIT_Z,
    state_machine::{
        plugin::SMPlugin,
        world_sm::{
            component::Moving,
            event::{ApplyPlayersActionsEv, FinishedMoveUnitsEv, MoveUnitsEv},
            state::WorldState,
        },
    },
    world::unit::component::UnitRoot,
};

pub struct WorldSMPlugin;
impl Plugin for WorldSMPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.init_state::<WorldState>()
            .add_event::<ApplyPlayersActionsEv>()
            .add_event::<MoveUnitsEv>()
            .add_event::<FinishedMoveUnitsEv>()
            .add_systems(Update, Self::update_moving)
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
            let progress = (m.elapsed * m.speed).clamp(0.0, 1.0);
            trans.translation = m.from.lerp(m.to, progress).extend(UNIT_Z);

            if progress == 1.0 {
                commands.entity(ent).remove::<Moving>();
            }
        }
    }

    fn apply_movement_step(
        hex_space: ResMut<HexSpace>,
        units: ResMut<Groups<Unit>>,
        mut players_actions: ResMut<PlayersActions>,
    ) {
        let mut world = (hex_space.into_inner(), units.into_inner());

        let mut occupied = vec![];
        world.apply_movement_step(&mut players_actions.0, &mut occupied);
    }

    fn move_units(
        mut commands: Commands,
        units_q: Query<&Transform, With<UnitRoot>>,
        hex_space: Res<HexSpace>,
        unit_ents: Res<Groups<Entity>>,
        units: Res<Groups<Unit>>,
        mut next_state: ResMut<NextState<WorldState>>,
    ) {
        for group_i in 0..units.inner.len() {
            for unit_i in 0..units.inner[group_i].len() {
                let unit_id = [group_i, unit_i];

                let unit = units.get_unit(&unit_id);
                let ent = unit_ents.get_unit(&unit_id);

                if let Ok(trans) = units_q.get(*ent) {
                    let moving = Moving::new(
                        1.0,
                        trans.translation.truncate(),
                        hex_space.ihex_to_pixel(unit.pos),
                    );
                    commands.entity(*ent).insert(moving);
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
            }
            next_state.set(WorldState::MoveUnits);
        }
    }

    fn spawn_attacks(
        mut commands: Commands,
        players_actions: Res<PlayersActions>,
        units: Groups<Unit>,
        mut next_state: ResMut<NextState<WorldState>>,
    ) {
        for group_i in 0..players_actions.0.len() {
            for (unit_i, unit_actions) in players_actions.0[group_i].actions.iter() {
                let u = units.get_unit(&[group_i, *unit_i]);
                for attack in unit_actions.attacks.iter(){
                    
                }
            }
        }
    }
}
