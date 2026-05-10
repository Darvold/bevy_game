// systems/game_over.rs
use bevy::prelude::*;
use crate::resources::{AppState, UiFont};

pub fn setup_game_over(mut commands: Commands, font: Res<UiFont>) {
    let font_handle = font.handle.clone();

    // Одна корневая сущность — и фон, и контент внутри
    commands.spawn((
        Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            display: Display::Flex,
            position_type: PositionType::Absolute,
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            row_gap: Val::Px(30.0),
            ..default()
        },
        BackgroundColor(Color::srgba(0.0, 0.0, 0.0, 0.8)),
        DespawnOnExit(AppState::GameOver), // ← ОДИН DespawnOnExit на корне
    ))
        .with_children(|parent| {
            // Заголовок
            parent.spawn((
                Text::new("ТЫ ПОГИБ"),
                TextFont { font: font_handle.clone(), font_size: 64.0, ..default() },
                TextColor(Color::srgb(1.0, 0.2, 0.2)),
            ));

            // Кнопка
            parent.spawn((
                Button,
                Node { padding: UiRect::all(Val::Px(20.0)), ..default() },
                BackgroundColor(Color::srgb(0.15, 0.15, 0.15)),
            ))
                .with_child((
                    Text::new("Вернуться в меню"),
                    TextFont { font: font_handle.clone(), font_size: 30.0, ..default() },
                    TextColor(Color::WHITE),
                ));
        });
}

pub fn game_over_buttons(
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

            if button_text.contains("меню") {
                next_state.set(AppState::MainMenu);
            }
        }
    }
}