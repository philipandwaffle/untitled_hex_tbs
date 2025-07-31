use bevy::{
    app::{Plugin, Update},
    ecs::{
        event::{Event, EventReader, EventWriter},
        resource::Resource,
        schedule::IntoScheduleConfigs,
        system::{Res, ResMut},
    },
    input::{ButtonInput, mouse::MouseButton},
    state::{
        app::AppExtStates,
        condition::in_state,
        state::{NextState, States},
    },
};

use crate::{
    turn::events::QueueMovementEv,
    world::{data::WorldData, unit::group::Groups},
};

#[derive(Event)]
pub struct SelectUnitEv(pub Option<[usize; 2]>);

#[derive(Event)]
pub struct SelectAttackEv(pub usize);

#[derive(Resource)]
pub struct TurnData {
    pub group_id: usize,
    pub unit: Option<[usize; 2]>,
    pub attack: Option<usize>,
}
impl Default for TurnData {
    fn default() -> Self {
        Self {
            group_id: 0,
            unit: None,
            attack: None,
        }
    }
}

pub struct TurnSMPlugin;
impl Plugin for TurnSMPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_event::<SelectAttackEv>()
            .add_event::<SelectUnitEv>()
            .insert_resource(TurnData::default())
            .init_state::<TurnState>()
            .add_systems(Update, update_turn_data)
            .add_systems(Update, select_unit.run_if(in_state(TurnState::SelectUnit)))
            .add_systems(Update, move_unit.run_if(in_state(TurnState::QueueMovement)));
    }
}

#[derive(States, Default, Debug, Clone, PartialEq, Eq, Hash)]
enum TurnState {
    #[default]
    SelectUnit,
    QueueMovement,
    QueueAttacks,
    EndTurn,
}

fn select_unit(
    mut turn_data: ResMut<TurnData>,
    mouse_input: Res<ButtonInput<MouseButton>>,
    groups: Res<Groups>,
    world_data: Res<WorldData>,
    mut next_state: ResMut<NextState<TurnState>>,
    mut select_unit_ev: EventWriter<SelectUnitEv>,
) {
    if mouse_input.just_released(MouseButton::Left) {
        if let Some(cur_hover_hex) = world_data.cur_hover_hex {
            let next_unit = groups.find_unit(cur_hover_hex);
            turn_data.unit = next_unit;
            select_unit_ev.write(SelectUnitEv(next_unit));
            if next_unit.is_some() {
                next_state.set(TurnState::QueueMovement);
            }
        }
    }
}

fn move_unit(
    turn_data: Res<TurnData>,
    mouse_input: Res<ButtonInput<MouseButton>>,
    mut groups: ResMut<Groups>,
    world_data: Res<WorldData>,
    mut next_state: ResMut<NextState<TurnState>>,
    mut select_attack_ev: EventReader<SelectAttackEv>,
    mut select_unit_ev: EventWriter<SelectUnitEv>,
    mut queue_movement_ev: EventWriter<QueueMovementEv>,
) {
    if !select_attack_ev.is_empty() {
        select_attack_ev.clear();

        next_state.set(TurnState::QueueAttacks);
    } else if mouse_input.just_released(MouseButton::Left) {
        if let Some(cur_hover_hex) = world_data.cur_hover_hex {
            let potential_unit = groups.find_unit(cur_hover_hex);
            select_unit_ev.write(SelectUnitEv(potential_unit));

            if potential_unit.is_none() {
                if let Some(unit_id) = turn_data.unit {
                    let u = groups.get_unit_mut(unit_id);

                    if u.can_move(cur_hover_hex) {
                        queue_movement_ev.write(QueueMovementEv::new(
                            unit_id[0],
                            u.pos_hex,
                            cur_hover_hex,
                        ));
                    }
                }
                next_state.set(TurnState::SelectUnit);
            }
        }
    }
}

fn attack_hex() {}

fn update_turn_data(
    mut turn_data: ResMut<TurnData>,
    mut select_unit_ev: EventReader<SelectUnitEv>,
    mut select_attack_ev: EventReader<SelectAttackEv>,
) {
    for select_unit in select_unit_ev.read() {
        turn_data.unit = select_unit.0;
    }
    for select_attack in select_attack_ev.read() {
        turn_data.attack = Some(select_attack.0);
    }
}
