use bevy::{
    app::{Plugin, Update},
    ecs::{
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

#[derive(Resource)]
pub struct TurnData {
    pub selected_unit: Option<[usize; 2]>,
    pub cur_action: ActionType,
}
impl Default for TurnData {
    fn default() -> Self {
        Self {
            selected_unit: None,
            cur_action: ActionType::None,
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
        app.insert_resource(TurnData::default())
            .init_state::<TurnState>()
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
) {
    if mouse_input.just_released(MouseButton::Left) {
        if let Some(cur_hover_hex) = world_data.cur_hover_hex {
            if let Some(selected_unit) = groups.find_unit(cur_hover_hex) {
                turn_data.selected_unit = Some(selected_unit);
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
) {
    if mouse_input.just_released(MouseButton::Left) {
        if let Some(cur_hover_hex) = world_data.cur_hover_hex {
            let potential_unit = groups.find_unit(cur_hover_hex);
            if potential_unit.is_none() {
                turn_data.selected_unit = None;
                next_state.set(TurnState::SelectUnit);
            } else if turn_data.selected_unit != potential_unit {
                turn_data.selected_unit = potential_unit;
            }
        }
    }
}
