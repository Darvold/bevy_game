// systems/player.rs
use bevy::prelude::*;
use crate::components::{Bullet, Health, Player, Velocity, Zombie};
use crate::resources::{AppState, InputConfig};

/// Создаём камеру и игрока
pub fn setup(mut commands: Commands) {
    commands.spawn((
        Sprite {
            color: Color::srgb(0.0, 0.5, 1.0),
            custom_size: Some(Vec2::new(48.0, 48.0)),
            ..default()
        },
        Transform::from_xyz(0.0, 0.0, 0.0),
        Velocity(Vec2::ZERO),
        Health { hp: 100.0 },
        Player,
        DespawnOnExit(AppState::Game)
    ));
}

/// Читаем клавиши и задаём направление скорости
pub fn player_input(
    keyboard: Res<ButtonInput<KeyCode>>,
    config: Res<InputConfig>,
    mut query: Query<&mut Velocity, With<Player>>,
) {
    let mut direction = Vec2::ZERO;

    if is_action_pressed(&keyboard, &config, "MoveUp")    { direction.y += 1.0; }
    if is_action_pressed(&keyboard, &config, "MoveDown")  { direction.y -= 1.0; }
    if is_action_pressed(&keyboard, &config, "MoveLeft")  { direction.x -= 1.0; }
    if is_action_pressed(&keyboard, &config, "MoveRight") { direction.x += 1.0; }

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


/// Стрельба — спавним пулю по направлению к мыши
/// Стрельба — спавним пулю по направлению к мыши
pub fn player_shoot(
    mut commands: Commands,
    keyboard: Res<ButtonInput<KeyCode>>,
    mouse: Res<ButtonInput<MouseButton>>,
    player_query: Query<&Transform, With<Player>>,
    window_query: Query<&Window>,
    camera_query: Query<(&Camera, &GlobalTransform)>,
) {
    let space_pressed = keyboard.just_pressed(KeyCode::Space);
    let lmb_pressed = mouse.just_pressed(MouseButton::Left);

    if !space_pressed && !lmb_pressed {
        return;
    }
    println!("[DEBUG] Стрельба активирована! Space: {}, LMB: {}", space_pressed, lmb_pressed);

    let Ok(player_transform) = player_query.single() else {
        println!("[DEBUG] ОШИБКА: Игрок не найден!");
        return;
    };
    println!("[DEBUG] Игрок найден на позиции: {:?}", player_transform.translation);

    let Ok(window) = window_query.single() else {
        println!("[DEBUG] ОШИБКА: Окно не найдено!");
        return;
    };

    // Берём ПЕРВУЮ попавшуюся камеру (а не single())
    let Some((camera, camera_transform)) = camera_query.iter().next() else {
        println!("[DEBUG] ОШИБКА: Камера не найдена! Всего камер: {}", camera_query.iter().count());
        return;
    };
    println!("[DEBUG] Камера получена (всего камер: {})", camera_query.iter().count());

    let Some(cursor_pos) = window.cursor_position() else {
        println!("[DEBUG] ОШИБКА: Курсор не на экране!");
        return;
    };
    println!("[DEBUG] Курсор на позиции: {:?}", cursor_pos);

    let Ok(world_pos) = camera.viewport_to_world_2d(camera_transform, cursor_pos) else {
        println!("[DEBUG] ОШИБКА: Не удалось перевести в мировые координаты!");
        return;
    };
    println!("[DEBUG] Мировая позиция курсора: {:?}", world_pos);

    let direction = (world_pos - player_transform.translation.truncate()).normalize_or_zero();
    let bullet_speed = 500.0;

    commands.spawn((
        Sprite {
            color: Color::srgb(1.0, 1.0, 0.0),
            custom_size: Some(Vec2::new(12.0, 12.0)),
            ..default()
        },
        Transform::from_translation(player_transform.translation),
        Velocity(direction * bullet_speed),
        Bullet { lifetime: 2.0 },
        DespawnOnExit(AppState::Game),
    ));

    println!("[DEBUG] Пуля создана! Направление: {:?}", direction);
}

/// Обновляем время жизни пуль и удаляем старые
pub fn bullet_lifetime(
    mut commands: Commands,
    time: Res<Time>,
    mut bullet_query: Query<(Entity, &mut Bullet)>,
) {
    for (entity, mut bullet) in bullet_query.iter_mut() {
        bullet.lifetime -= time.delta_secs();
        if bullet.lifetime <= 0.0 {
            commands.entity(entity).despawn();
        }
    }
}

/// Применяем скорость ко ВСЕМ сущностям с Velocity (игрок, пули, зомби — все)
pub fn apply_movement(
    time: Res<Time>,
    mut query: Query<(&Velocity, &mut Transform)>,
) {
    for (velocity, mut transform) in query.iter_mut() {
        transform.translation.x += velocity.0.x * time.delta_secs();
        transform.translation.y += velocity.0.y * time.delta_secs();
    }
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


/// Столкновение игрока с зомби: наносит урон и отбрасывает зомби
pub fn player_zombie_collision(
    mut commands: Commands,
    mut player_query: Query<(Entity, &Transform, &mut Health), With<Player>>,
    zombie_query: Query<&Transform, (With<Zombie>, Without<Player>)>,
    mut next_state: ResMut<NextState<AppState>>,
    time: Res<Time>,
) {
    let Ok((player_entity, player_transform, mut health)) = player_query.single_mut() else { return };

    let player_radius = 24.0;
    let zombie_radius = 24.0;
    let collision_distance = player_radius + zombie_radius;
    let damage_per_second = 20.0; // Урон в секунду при контакте

    for zombie_transform in zombie_query.iter() {
        let distance = player_transform.translation.distance(zombie_transform.translation);
        if distance < collision_distance {
            health.hp -= damage_per_second * time.delta_secs();

            // Если здоровье кончилось — смерть
            if health.hp <= 0.0 {
                commands.entity(player_entity).despawn();
                next_state.set(AppState::GameOver);
            }
        }
    }
}

/// Физическая коллизия: игрок не может проходить сквозь зомби
pub fn player_zombie_pushback(
    mut player_query: Query<&mut Transform, With<Player>>,
    zombie_query: Query<&Transform, (With<Zombie>, Without<Player>)>,
) {
    let Ok(mut player_transform) = player_query.single_mut() else { return };

    let player_radius = 24.0;
    let zombie_radius = 24.0;
    let min_distance = player_radius + zombie_radius;

    for zombie_transform in zombie_query.iter() {
        let delta = player_transform.translation.truncate() - zombie_transform.translation.truncate();
        let distance = delta.length();

        if distance < min_distance && distance > 0.0 {
            // На сколько нужно оттолкнуть игрока
            let overlap = min_distance - distance;
            let push_direction = delta.normalize();
            player_transform.translation.x += push_direction.x * overlap;
            player_transform.translation.y += push_direction.y * overlap;
        }
    }
}