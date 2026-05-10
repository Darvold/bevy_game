// systems/hud.rs
use bevy::prelude::*;
use crate::components::Health;
use crate::components::Player;
use crate::resources::AppState;

/// Компонент-маркер для текста здоровья (чтобы обновлять его)
#[derive(Component)]
pub struct HealthText;

/// Создаём HUD при входе в игру
pub fn setup_hud(mut commands: Commands) {
    // Корневой контейнер HUD (в левом верхнем углу)
    commands.spawn((
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(20.0),
            left: Val::Px(20.0),
            ..default()
        },
        DespawnOnExit(AppState::Game), // Удалится при выходе из игры
    ))
        .with_children(|parent| {
            // Текст здоровья
            parent.spawn((
                Text::new("HP: 100"),
                TextFont {
                    font_size: 28.0,
                    ..default()
                },
                TextColor(Color::srgb(1.0, 0.3, 0.3)),
                HealthText, // Маркер для обновления
            ));
        });
}

/// Обновляем текст здоровья каждый кадр
pub fn update_health_text(
    player_query: Query<&Health, With<Player>>,
    mut text_query: Query<&mut Text, With<HealthText>>,
) {
    if let Ok(health) = player_query.single() {
        for mut text in text_query.iter_mut() {
            *text = Text::new(format!("HP: {:.0}", health.hp));
        }
    }
}