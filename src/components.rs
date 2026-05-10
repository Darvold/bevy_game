// components.rs
use bevy::prelude::*;

#[derive(Component)]
pub struct Velocity(pub Vec2);

/// Маркер игрока (чтобы зомби знали, к кому идти)
#[derive(Component)]
pub struct Player;

/// Маркер зомби
#[derive(Component)]
pub struct Zombie;

/// Компонент для пули
#[derive(Component)]
pub struct Bullet {
    /// Время жизни пули в секундах
    pub lifetime: f32,
}

/// Компонент здоровья (для будущего)
#[derive(Component)]
pub struct Health {
    pub hp: f32,
}