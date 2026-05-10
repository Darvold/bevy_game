// systems/pause.rs
use bevy::prelude::*;
use crate::resources::{AppState, UiFont};

/// Создаём UI паузы
pub fn spawn_pause_menu(mut commands: Commands, font: Res<UiFont>) {
    let font_handle = font.handle.clone();

    // Единый контейнер — и фон, и кнопки внутри ОДНОЙ сущности
    commands.spawn((
        Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            display: Display::Flex,
            position_type: PositionType::Absolute,
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            row_gap: Val::Px(20.0),
            ..default()
        },
        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.5)),
        DespawnOnExit(AppState::Paused), // ← ОДИН DespawnOnExit на корне
    ))
        .with_children(|parent| {
            // Заголовок
            parent.spawn((
                Text::new("Пауза"),
                TextFont {
                    font: font_handle.clone(),
                    font_size: 48.0,
                    ..default()
                },
                TextColor(Color::WHITE),
            ));

            // Кнопка "Продолжить"
            parent.spawn((
                Button,
                Node {
                    padding: UiRect::all(Val::Px(20.0)),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.15, 0.15, 0.15)),
            ))
                .with_child((
                    Text::new("Продолжить"),
                    TextFont {
                        font: font_handle.clone(),
                        font_size: 30.0,
                        ..default()
                    },
                    TextColor(Color::WHITE),
                ));

            // Кнопка "Настройки"
            parent.spawn((
                Button,
                Node {
                    padding: UiRect::all(Val::Px(20.0)),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.15, 0.15, 0.15)),
            ))
                .with_child((
                    Text::new("Настройки"),
                    TextFont {
                        font: font_handle.clone(),
                        font_size: 30.0,
                        ..default()
                    },
                    TextColor(Color::WHITE),
                ));

            // Кнопка "Выход в меню"
            parent.spawn((
                Button,
                Node {
                    padding: UiRect::all(Val::Px(20.0)),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.15, 0.15, 0.15)),
            ))
                .with_child((
                    Text::new("Выход в меню"),
                    TextFont {
                        font: font_handle.clone(),
                        font_size: 30.0,
                        ..default()
                    },
                    TextColor(Color::WHITE),
                ));
        });
}

/// Обработка кнопок паузы
pub fn pause_buttons(
    mut interaction_query: Query<(&Interaction, &Children), (Changed<Interaction>, With<Button>)>,
    text_query: Query<&Text>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    for (interaction, children) in interaction_query.iter_mut() {
        if *interaction == Interaction::Pressed {
            let button_text = children.iter()
                .filter_map(|child| text_query.get(child).ok())
                .map(|text| text.to_string())
                .collect::<String>();

            match button_text.as_str() {
                "Продолжить" => next_state.set(AppState::Game),
                "Выход в меню" => next_state.set(AppState::MainMenu),
                _ => {}
            }
        }
    }
}

/// Обработка ESC
pub fn handle_escape(
    keyboard: Res<ButtonInput<KeyCode>>,
    current_state: Res<State<AppState>>,
    mut next_state: ResMut<NextState<AppState>>,
) {
    if keyboard.just_pressed(KeyCode::Escape) {
        match current_state.get() {
            AppState::Game => next_state.set(AppState::Paused),
            AppState::Paused => next_state.set(AppState::Game),
            _ => {}
        }
    }
}