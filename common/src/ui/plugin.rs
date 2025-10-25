use bevy::{
    app::{Plugin, Update},
    ecs::{
        component::Component,
        event::{Event, EventWriter},
        query::{Changed, With},
        schedule::IntoScheduleConfigs,
        system::{Query, ResMut},
    },
    state::state::{FreelyMutableState, NextState, States},
    ui::{BackgroundColor, Interaction, widget::Button},
};

use crate::ui::{component::ButtonColors, scrolling_list::plugin::ScrollingListPlugin};

pub struct CommonUIPlugin;
impl Plugin for CommonUIPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_plugins(ScrollingListPlugin)
            .add_systems(Update, (Self::update_button_color,).chain());
    }
}
impl CommonUIPlugin {
    fn update_button_color(
        mut interaction_query: Query<
            (&Interaction, &mut BackgroundColor, &ButtonColors),
            (Changed<Interaction>, With<Button>),
        >,
    ) {
        for (interaction, mut background_color, colors) in &mut interaction_query {
            match *interaction {
                Interaction::Pressed => {
                    *background_color = BackgroundColor(colors.press);
                }
                Interaction::Hovered => {
                    *background_color = BackgroundColor(colors.hover);
                }
                Interaction::None => {
                    *background_color = BackgroundColor(colors.normal);
                }
            }
        }
    }

    pub fn handle_button_press<C: Component, E: Event + Default>(
        buttons: Query<&Interaction, (Changed<Interaction>, With<C>)>,
        mut ev: EventWriter<E>,
    ) {
        for i in buttons {
            if *i == Interaction::Pressed {
                ev.write(E::default());
            }
        }
    }

    pub fn handle_back_button_press<C: Component, S: States + FreelyMutableState>(
        buttons: Query<&Interaction, (Changed<Interaction>, With<C>)>,
        mut states: ResMut<NextState<S>>,
        next_state: S,
    ) {
        for i in buttons {
            if *i == Interaction::Pressed {
                states.set(next_state.clone());
            }
        }
    }
}
