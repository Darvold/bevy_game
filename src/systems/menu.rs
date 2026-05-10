// systems/menu.rs
use bevy::prelude::*;
use bevy::app::AppExit;
use crate::resources::{AppState, UiFont, UiRoot};

/// Создаём UI главного меню
pub fn setup_main_menu(mut commands: Commands, font: Res<UiFont>) {
    let font_handle = font.handle.clone();

    commands.spawn((
        Node {
            width: Val::Percent(100.0),
            height: Val::Percent(100.0),
            display: Display::Flex,
            flex_direction: FlexDirection::Column,
            justify_content: JustifyContent::Center,
            align_items: AlignItems::Center,
            row_gap: Val::Px(20.0),
            ..default()
        },
        UiRoot, DespawnOnExit(AppState::MainMenu),
    ))
        .with_children(|parent| {
            // Заголовок
            parent.spawn((
                Text::new("Dead Town"),
                TextFont {
                    font: font_handle.clone(),
                    font_size: 48.0,
                    ..default()
                },
                TextColor(Color::WHITE),
            ));

            // Кнопка "Играть"
            parent.spawn((
                Button,
                Node { padding: UiRect::all(Val::Px(20.0)), ..default() },
                BackgroundColor(Color::srgb(0.15, 0.15, 0.15))
            ))
                .with_child((
                    Text::new("Играть"),
                    TextFont { font: font_handle.clone(), font_size: 30.0, ..default() },
                    TextColor(Color::WHITE),
                ));

            // Кнопка "Настройки"
            parent.spawn((
                Button,
                Node { padding: UiRect::all(Val::Px(20.0)), ..default() },
                BackgroundColor(Color::srgb(0.15, 0.15, 0.15))
            ))
                .with_child((
                    Text::new("Настройки"),
                    TextFont { font: font_handle.clone(), font_size: 30.0, ..default() },
                    TextColor(Color::WHITE),
                ));

            // Кнопка "Выход"
            parent.spawn((
                Button,
                Node { padding: UiRect::all(Val::Px(20.0)), ..default() },
                BackgroundColor(Color::srgb(0.15, 0.15, 0.15))
            ))
                .with_child((
                    Text::new("Выход"),
                    TextFont { font: font_handle.clone(), font_size: 30.0, ..default() },
                    TextColor(Color::WHITE),
                ));
        });
}

/// Обработка нажатий в главном меню
pub fn menu_buttons(
    mut interaction_query: Query<(&Interaction, &Children), (Changed<Interaction>, With<Button>)>,
    text_query: Query<&Text>,
    mut next_state: ResMut<NextState<AppState>>,
    mut exit: MessageWriter<AppExit>,
) {
    for (interaction, children) in interaction_query.iter_mut() {
        if *interaction == Interaction::Pressed {
            let button_text = children.iter()
                .filter_map(|child| text_query.get(child).ok())
                .map(|text| text.to_string())
                .collect::<String>();

            match button_text.as_str() {
                "Играть" => next_state.set(AppState::Game),
                "Выход" => {
                    let _ = exit.write(AppExit::Success); // let _ = игнорирует возвращаемое значение
                }
                _ => {}
            }
        }
    }
}