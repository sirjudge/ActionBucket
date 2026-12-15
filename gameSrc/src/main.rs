use bevy::prelude::*;
use avian2d::PhysicsPlugins;

use crate::{
    game::{
        map::MapPlugin,
        state::{GameState, UiState},
    },
    systems::{
        MenuSwapPlugin,
        client::{
            cursor::CursorPlugin, debug::DebugPlugin, in_game::InGamePlugin,
            lobby_client::LobbyClientPlugin,
        },
        inputs::input::InputPlugin,
        main_menu::MainMenuPlugin,
        server::server::ServerPlugin,
    },
};

pub mod game;
pub mod infra;
pub mod systems;
pub mod ui;

fn main() -> AppExit {
    App::new().add_plugins(AppPlugin).run()
}

pub struct AppPlugin;

impl Plugin for AppPlugin {
    fn build(&self, app: &mut App) {
        app.add_plugins(
            DefaultPlugins.set(WindowPlugin {
                primary_window: Window {
                    title: "Action Bucket".to_string(),
                    fit_canvas_to_parent: true,
                    ..default()
                }
                .into(),
                ..default()
            }),
        );

        app.insert_state(UiState::MainMenu)
            .insert_state(GameState::Initializing);

        // We explicitly add the input plugin first and then the everything else to ensure we have
        // properly initialized any input related resource before all else to ensure inpurs are
        // properly initialized
        app.add_plugins((PhysicsPlugins::default(), InputPlugin));

        app.add_plugins((
            infra::audio::plugin,
            LobbyClientPlugin,
            CursorPlugin,
            MainMenuPlugin,
            MenuSwapPlugin,
            DebugPlugin,
            ServerPlugin,
        ));

        app.add_plugins((InGamePlugin, MapPlugin));
        // app.configure_sets(Update, (AppSystems::Update,).chain());

        // Spawn the main camera.
        app.add_systems(Startup, spawn_camera.spawn());

        app.add_systems(PostStartup, initialization_complete);
    }
}

fn initialization_complete(mut next_game_state: ResMut<NextState<GameState>>) {
    next_game_state.set(GameState::Initialized);
}

//TODO: This came from the bevy tutorial but I don't think I need to care that much about
// it for now
// High-level groupings of systems for the app in the `Update` schedule.
// When adding a new variant, make sure to order it in the `configure_sets`
// call above.
// #[derive(SystemSet, Debug, Clone, Copy, Eq, PartialEq, Hash, PartialOrd, Ord)]
// enum AppSystems {
// TickTimers,
// RecordInput,
// Do everything else (consider splitting this into further variants).
//     Update,
// }

fn spawn_camera() -> impl Scene {
    bsn! {
        Camera2d
    }
}
