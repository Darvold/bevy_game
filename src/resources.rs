// resources.rs
use bevy::prelude::*;
use std::collections::HashMap;

#[derive(States, Debug, Clone, Copy, PartialEq, Eq, Hash, Default)]
pub enum AppState {
    #[default]
    Loading,      // ← теперь стартовое состояние
    MainMenu,
    Game,
    Paused,
    GameOver,
}

#[derive(Component)]
pub struct UiRoot;

#[derive(Resource)]
pub struct UiFont {
    pub handle: Handle<Font>,
}

#[derive(Resource)]
pub struct InputConfig {
    pub bindings: HashMap<String, Vec<KeyCode>>,
    pub base_speed: f32,
    pub sprint_multiplier: f32,
}

impl Default for InputConfig {
    fn default() -> Self {
        let mut bindings = HashMap::new();
        bindings.insert("MoveUp".to_string(), vec![KeyCode::KeyW, KeyCode::ArrowUp]);
        bindings.insert("MoveDown".to_string(), vec![KeyCode::KeyS, KeyCode::ArrowDown]);
        bindings.insert("MoveLeft".to_string(), vec![KeyCode::KeyA, KeyCode::ArrowLeft]);
        bindings.insert("MoveRight".to_string(), vec![KeyCode::KeyD, KeyCode::ArrowRight]);
        bindings.insert("Sprint".to_string(), vec![KeyCode::ShiftLeft, KeyCode::ShiftRight]);
        Self {
            bindings,
            base_speed: 200.0,
            sprint_multiplier: 1.8,
        }
    }
}