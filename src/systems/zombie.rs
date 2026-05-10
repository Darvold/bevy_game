// systems/zombie.rs
use bevy::prelude::*;
use rand::rng;
use rand::Rng;
use crate::components::{Bullet, Player, Velocity, Zombie};
use crate::resources::AppState;

#[derive(Resource)]
pub struct ZombieConfig {
    pub spawn_interval: f32,
    pub max_zombies: u32,
    pub zombie_speed: f32,
    pub spawn_radius: f32,
}

impl Default for ZombieConfig {
    fn default() -> Self {
        Self {
            spawn_interval: 1.5,
            max_zombies: 20,
            zombie_speed: 80.0,
            spawn_radius: 400.0,
        }
    }
}

#[derive(Resource)]
pub struct ZombieSpawnTimer(pub f32);

impl Default for ZombieSpawnTimer {
    fn default() -> Self {
        Self(0.0)
    }
}

/// Спавним зомби по таймеру
pub fn zombie_spawner(
    mut commands: Commands,
    time: Res<Time>,
    mut timer: ResMut<ZombieSpawnTimer>,
    config: Res<ZombieConfig>,
    zombie_query: Query<Entity, With<Zombie>>,
) {
    timer.0 -= time.delta_secs();

    if timer.0 <= 0.0 && zombie_query.iter().count() < config.max_zombies as usize {
        timer.0 = config.spawn_interval;

        let mut rng = rng();
        let angle = rng.random_range(0.0..std::f32::consts::TAU);
        let x = angle.cos() * config.spawn_radius;
        let y = angle.sin() * config.spawn_radius;

        commands.spawn((
            Sprite {
                color: Color::srgb(1.0, 0.0, 0.0),
                custom_size: Some(Vec2::new(48.0, 48.0)),
                ..default()
            },
            Transform::from_xyz(x, y, 0.0),
            Zombie,
            Velocity(Vec2::ZERO),
            DespawnOnExit(AppState::Game)
        ));
    }
}

/// Зомби движутся к игроку
pub fn zombie_ai(
    player_query: Query<&Transform, With<Player>>,
    mut zombie_query: Query<(&mut Velocity, &Transform), With<Zombie>>,
    config: Res<ZombieConfig>,
) {
    if let Ok(player_transform) = player_query.single() {
        for (mut velocity, transform) in zombie_query.iter_mut() {
            let direction = player_transform.translation.truncate() - transform.translation.truncate();
            let distance = direction.length();

            if distance > 0.0 {
                velocity.0 = direction.normalize() * config.zombie_speed;
            }
        }
    }
}

/// Применяем скорость к зомби
/*pub fn apply_zombie_movement(
    time: Res<Time>,
    mut query: Query<(&Velocity, &mut Transform), With<Zombie>>,
) {
    for (velocity, mut transform) in query.iter_mut() {
        transform.translation.x += velocity.0.x * time.delta_secs();
        transform.translation.y += velocity.0.y * time.delta_secs();
    }
}*/

/// Обработка столкновений: пуля × зомби
pub fn bullet_zombie_collision(
    mut commands: Commands,
    bullet_query: Query<(Entity, &Transform), With<Bullet>>,
    zombie_query: Query<(Entity, &Transform), With<Zombie>>,
) {
    let bullet_radius = 6.0;
    let zombie_radius = 24.0;
    let collision_threshold = bullet_radius + zombie_radius;

    for (bullet_entity, bullet_transform) in bullet_query.iter() {
        for (zombie_entity, zombie_transform) in zombie_query.iter() {
            let distance = bullet_transform.translation.distance(zombie_transform.translation);
            if distance < collision_threshold {
                commands.entity(bullet_entity).despawn();
                commands.entity(zombie_entity).despawn();
                break;
            }
        }
    }
}