use bevy::{
    app::{Plugin, Update},
    ecs::{
        query::{Changed, With},
        schedule::IntoScheduleConfigs,
        system::Query,
    },
    ui::{BackgroundColor, Interaction, widget::Button},
};

use crate::ui::component::ButtonColors;

pub struct CommonUIPlugin;
impl Plugin for CommonUIPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        app.add_systems(Update, (update_button_color).chain());
    }
}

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
