// main.rs
use bevy::prelude::*;

mod components;
mod resources;
mod systems;

use resources::{AppState, InputConfig, UiRoot};
use systems::menu::{menu_buttons, setup_main_menu};
use systems::pause::{handle_escape, pause_buttons, spawn_pause_menu};
use systems::player::{apply_movement, player_input, setup as setup_game};

fn despawn_ui(mut commands: Commands, query: Query<Entity, With<UiRoot>>) {
    for entity in query.iter() {
        commands.entity(entity).despawn();
    }
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins.set(WindowPlugin {
            primary_window: Some(Window {
                title: "Dead Town".to_string(),
                visible: true,
                ..default()
            }),
            ..default()
        }))
        .init_resource::<InputConfig>()
        .init_state::<AppState>()
        // OnEnter сам вызывает setup_main_menu при входе в MainMenu
        .add_systems(Startup, setup_main_menu)
        .add_systems(OnEnter(AppState::MainMenu), setup_main_menu)
        .add_systems(OnExit(AppState::MainMenu), despawn_ui)
        .add_systems(Update, menu_buttons.run_if(in_state(AppState::MainMenu)))
        .add_systems(OnEnter(AppState::Game), setup_game)
        .add_systems(Update, (player_input, apply_movement).run_if(in_state(AppState::Game)))
        .add_systems(OnEnter(AppState::Paused), spawn_pause_menu)
        .add_systems(OnExit(AppState::Paused), despawn_ui)
        .add_systems(Update, pause_buttons.run_if(in_state(AppState::Paused)))
        .add_systems(Update, handle_escape.run_if(in_state(AppState::Game)))
        .add_systems(Update, handle_escape.run_if(in_state(AppState::Paused)))
        .run();
}
