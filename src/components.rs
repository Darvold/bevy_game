// components.rs
use bevy::prelude::*;

// Компонент скорости — просто вектор
#[derive(Component)]
pub struct Velocity(pub Vec2);