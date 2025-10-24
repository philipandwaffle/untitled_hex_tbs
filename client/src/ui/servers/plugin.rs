use bevy::{
    app::{Plugin, Update},
    color::Color,
    ecs::{
        children,
        event::{EventReader, EventWriter},
        query::{Changed, With},
        schedule::{
            IntoScheduleConfigs,
            common_conditions::{resource_added, resource_changed, resource_exists_and_changed},
        },
        system::{Commands, Query, Res, ResMut},
    },
    prelude::SpawnRelated,
    state::{
        condition::in_state,
        state::{NextState, OnEnter, OnExit},
    },
    ui::{FlexDirection, Interaction},
};
use common::{
    consts::SCROLL_LINE_HEIGHT,
    ui::{
        bundle::{ButtonContainer, ContainerBundle, TextContainer},
        plugin::CommonUIPlugin,
        scrolling_list::{
            event::ListItemEv, plugin::ScrollingListPlugin, system_set::SpawnScrollingList,
        },
    },
};

use crate::{
    state_machine::{
        game_sm::state::GameState,
        net_sm::{
            event::{ConnectEv, ScanServersEv},
            resource::ValidServers,
        },
    },
    ui::{
        plugin::UIPlugin,
        servers::component::{
            BackButton, ConnectButton, RefreshButton, ServerListMarker, ServerListRoot, ServersRoot,
        },
    },
};

pub struct ServerListPlugin;
impl Plugin for ServerListPlugin {
    fn build(&self, app: &mut bevy::app::App) {
        ScrollingListPlugin::register::<ServerListRoot, ServerListMarker, usize>(
            app,
            OnEnter(GameState::ServerList),
            "Server List",
        );

        app.add_systems(
            OnEnter(GameState::ServerList),
            Self::spawn_ui.before(SpawnScrollingList),
        )
        .add_systems(
            OnExit(GameState::ServerList),
            UIPlugin::despawn_root::<ServersRoot>,
        )
        .add_systems(
            Update,
            (
                Self::handle_connect_button,
                CommonUIPlugin::handle_button_press::<RefreshButton, ScanServersEv>,
                (|buttons: Query<&Interaction, (Changed<Interaction>, With<BackButton>)>,
                  states: ResMut<NextState<GameState>>| {
                    CommonUIPlugin::handle_back_button_press(buttons, states, GameState::MainMenu);
                })
                .run_if(in_state(GameState::ServerList)),
                Self::update_server_list.run_if(resource_exists_and_changed::<ValidServers>),
            ),
        );
    }
}
impl ServerListPlugin {
    fn spawn_ui(mut commands: Commands) {
        let a = 0.2;
        let root_container = (
            ContainerBundle::default()
                .with_width(100.0)
                .with_height(100.0)
                .with_flex_dir(FlexDirection::Column),
            ServersRoot,
        );

        let top_container = ContainerBundle::default()
            .with_width(100.0)
            .with_height(10.0)
            .with_flex_dir(FlexDirection::Row);

        let back_button = (ButtonContainer::back().with_width(50.0), BackButton);
        let refresh_button = (ButtonContainer::menu().with_width(50.0), RefreshButton);

        let server_list_root = (
            ServerListRoot,
            ContainerBundle::default()
                .with_width(100.0)
                .with_height(90.0)
                .with_color(Color::hsla(0.0, 0.65, 0.65, a)),
        );

        commands.spawn((
            root_container,
            children![
                (
                    top_container,
                    children![
                        (back_button, children![TextContainer::from_text("Back")]),
                        (
                            refresh_button,
                            children![TextContainer::from_text("Refresh")]
                        )
                    ]
                ),
                server_list_root
            ],
        ));
    }

    fn handle_connect_button(
        buttons: Query<(&Interaction, &ConnectButton), Changed<Interaction>>,
        mut ev: EventWriter<ConnectEv>,
    ) {
        for (i, connect_button) in buttons {
            if *i == Interaction::Pressed {
                ev.write(ConnectEv::new(connect_button.address));
            }
        }
    }

    fn update_server_list(
        mut commands: Commands,
        valid_servers: Res<ValidServers>,
        mut list_item_ev: EventWriter<ListItemEv<usize, ServerListRoot>>,
    ) {
        list_item_ev.write(ListItemEv::Clear);
        let container = ButtonContainer::menu()
            .with_width(100.0)
            .with_height_px(SCROLL_LINE_HEIGHT * 2.0);

        for i in 0..valid_servers.0.len() {
            let server = &valid_servers.0[i];
            let list_item_ent = commands
                .spawn((
                    container.clone(),
                    ConnectButton::new(server.address),
                    children![
                        TextContainer::default().with_text(&format!("Client: {}", server.address))
                    ],
                ))
                .id();

            list_item_ev.write(ListItemEv::new_add(i, list_item_ent));
        }
    }
}
