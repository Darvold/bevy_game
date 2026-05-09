// systems/player.rs
use bevy::prelude::*;
use crate::components::Velocity;
use crate::resources::InputConfig;

/// Создаём камеру и игрока
pub fn setup(mut commands: Commands) {
    commands.spawn(Camera2d);

    commands.spawn((
        Sprite {
            color: Color::srgb(0.0, 0.5, 1.0),
            custom_size: Some(Vec2::new(64.0, 64.0)),
            ..default()
        },
        Transform::from_xyz(0.0, 0.0, 0.0),
        Velocity(Vec2::ZERO),
    ));
}

/// Вспомогательная функция: проверяет, нажата ли хоть одна клавиша действия
fn is_action_pressed(
    keyboard: &Res<ButtonInput<KeyCode>>,
    config: &InputConfig,
    action: &str,
) -> bool {
    if let Some(keys) = config.bindings.get(action) {
        for key in keys {
            if keyboard.pressed(*key) {
                return true;
            }
        }
    }
    false
}

/// Читаем клавиши и задаём направление скорости с учётом конфига
pub fn player_input(
    keyboard: Res<ButtonInput<KeyCode>>,
    config: Res<InputConfig>,
    mut query: Query<&mut Velocity>,
) {
    let mut direction = Vec2::ZERO;

    // Движение
    if is_action_pressed(&keyboard, &config, "MoveUp")    { direction.y += 1.0; }
    if is_action_pressed(&keyboard, &config, "MoveDown")  { direction.y -= 1.0; }
    if is_action_pressed(&keyboard, &config, "MoveLeft")  { direction.x -= 1.0; }
    if is_action_pressed(&keyboard, &config, "MoveRight") { direction.x += 1.0; }

    // Бег
    let speed_multiplier = if is_action_pressed(&keyboard, &config, "Sprint") {
        config.sprint_multiplier
    } else {
        1.0
    };

    let speed = config.base_speed * speed_multiplier;

    for mut velocity in query.iter_mut() {
        velocity.0 = direction.normalize_or_zero() * speed;
    }
}

/// Применяем скорость к позиции (движение)
pub fn apply_movement(
    time: Res<Time>,
    mut query: Query<(&Velocity, &mut Transform)>,
) {
    for (velocity, mut transform) in query.iter_mut() {
        transform.translation.x += velocity.0.x * time.delta_secs();
        transform.translation.y += velocity.0.y * time.delta_secs();
    }
}