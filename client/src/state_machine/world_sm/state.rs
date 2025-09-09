use bevy::state::state::States;
use strum_macros::EnumIter;

#[derive(EnumIter, States, Default, Debug, Clone, PartialEq, Eq, Hash)]
pub enum WorldState {
    #[default]
    Idle,
    MoveUnits,
    MovingUnits,
    Attack,
    Attacking,
}
