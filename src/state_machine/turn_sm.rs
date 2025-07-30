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

use crate::world::{data::WorldData, unit::group::Groups};

#[derive(Event)]
pub struct SelectUnitEv(pub Option<[usize; 2]>);

#[derive(Event)]
pub struct SelectAttackEv(pub u32);

#[derive(Resource)]
pub struct TurnData {
    pub unit: Option<[usize; 2]>,
    pub cur_action: ActionType,
    pub attack: Option<u32>,
}
impl Default for TurnData {
    fn default() -> Self {
        Self {
            unit: None,
            cur_action: ActionType::None,
            attack: None,
        }
    }
}

enum ActionType {
    None,
    Move,
    Attack,
}

pub struct TurnPlugin;
impl Plugin for TurnPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_event::<SelectAttackEv>()
            .add_event::<SelectUnitEv>()
            .insert_resource(TurnData::default())
            .init_state::<TurnState>()
            .add_systems(Update, update_turn_data)
            .add_systems(Update, select_unit.run_if(in_state(TurnState::SelectUnit)))
            .add_systems(
                Update,
                choose_action.run_if(in_state(TurnState::ChooseAction)),
            );
    }
}

#[derive(States, Default, Debug, Clone, PartialEq, Eq, Hash)]
enum TurnState {
    #[default]
    SelectUnit,
    ChooseAction,
    SelectDestHex,
    SelectAttack,
    SelectTargetHex,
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
                next_state.set(TurnState::ChooseAction);
            }
        }
    }
}

fn choose_action(
    mut turn_data: ResMut<TurnData>,
    mouse_input: Res<ButtonInput<MouseButton>>,
    groups: Res<Groups>,
    world_data: Res<WorldData>,
    mut next_state: ResMut<NextState<TurnState>>,
    mut select_attack_ev: EventReader<SelectAttackEv>,
    mut select_unit_ev: EventWriter<SelectUnitEv>,
) {
    if !select_attack_ev.is_empty() {
        for ev in select_attack_ev.read() {
            let next_attack = Some(ev.0);
            if next_attack == turn_data.attack {
                turn_data.attack = None;
            } else {
                turn_data.attack = next_attack;
            }
        }
    } else if mouse_input.just_released(MouseButton::Left) {
        if let Some(cur_hover_hex) = world_data.cur_hover_hex {
            let potential_unit = groups.find_unit(cur_hover_hex);
            select_unit_ev.write(SelectUnitEv(potential_unit));

            if potential_unit.is_none() {
                next_state.set(TurnState::SelectUnit);
            }
        }
    }
}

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
