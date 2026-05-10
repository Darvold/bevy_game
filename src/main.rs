// main.rs
use bevy::prelude::*;

mod components;
mod resources;
mod systems;

use systems::hud::{setup_hud, update_health_text};
use resources::{AppState, InputConfig, UiFont};
use systems::game_over::{game_over_buttons, setup_game_over};
use systems::menu::{menu_buttons, setup_main_menu};
use systems::pause::{handle_escape, pause_buttons, spawn_pause_menu};
use systems::player::{
    apply_movement, bullet_lifetime, player_input, player_shoot,
    player_zombie_collision, player_zombie_pushback, setup as setup_game,
};
use systems::zombie::{
    bullet_zombie_collision, zombie_ai,
    zombie_spawner, ZombieConfig, ZombieSpawnTimer,
};

fn load_font_and_enter_menu(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    let handle = asset_server.load("fonts/FiraMono-Medium.ttf");
    commands.insert_resource(UiFont { handle });
    next_state.set(AppState::MainMenu);
}

fn setup_camera(mut commands: Commands) {
    commands.spawn(Camera2d);
}

fn main() {
    App::new()
        .add_plugins(DefaultPlugins)
        .init_resource::<InputConfig>()
        .init_resource::<ZombieConfig>()
        .init_resource::<ZombieSpawnTimer>()
        .init_state::<AppState>()
        .add_systems(Startup, (setup_camera, load_font_and_enter_menu))
        // Главное меню
        .add_systems(OnEnter(AppState::MainMenu), setup_main_menu)
        .add_systems(Update, menu_buttons.run_if(in_state(AppState::MainMenu)))
        // Игра
        .add_systems(OnEnter(AppState::Game), (
            setup_game,
            setup_hud,
        ).chain())
        .add_systems(Update, (
            update_health_text,
            player_input,
            player_shoot,
            bullet_lifetime,
            zombie_spawner,
            zombie_ai,
            apply_movement,
            bullet_zombie_collision,
            player_zombie_collision,
            player_zombie_pushback,
            ApplyDeferred,
        ).run_if(in_state(AppState::Game)).chain())
        // Пауза
        .add_systems(OnEnter(AppState::Paused), spawn_pause_menu)
        .add_systems(Update, pause_buttons.run_if(in_state(AppState::Paused)))
        // Game Over
        .add_systems(OnEnter(AppState::GameOver), setup_game_over)
        .add_systems(Update, game_over_buttons.run_if(in_state(AppState::GameOver)))
        // ESC
        .add_systems(Update, handle_escape.run_if(in_state(AppState::Game)))
        .add_systems(Update, handle_escape.run_if(in_state(AppState::Paused)))
        .run();
}