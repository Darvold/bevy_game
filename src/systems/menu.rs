// systems/menu.rs
use bevy::prelude::*;
use crate::resources::{AppState, UiRoot};
use bevy::app::AppExit;
/// Создаём UI главного меню
pub fn setup_main_menu(mut commands: Commands) {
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
        UiRoot,
    ))
        .with_children(|parent| {
            parent.spawn((
                Text::new("Dead Town"),
                TextFont { font_size: 48.0, ..default() },
                TextColor(Color::WHITE),
            ));

            parent.spawn((
                Button,
                Node {
                    padding: UiRect::all(Val::Px(20.0)),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.15, 0.15, 0.15)),
            ))
                .with_child((
                    Text::new("Играть"),
                    TextFont { font_size: 30.0, ..default() },
                    TextColor(Color::WHITE),
                ));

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
                    TextFont { font_size: 30.0, ..default() },
                    TextColor(Color::WHITE),
                ));

            parent.spawn((
                Button,
                Node {
                    padding: UiRect::all(Val::Px(20.0)),
                    ..default()
                },
                BackgroundColor(Color::srgb(0.15, 0.15, 0.15)),
            ))
                .with_child((
                    Text::new("Выход"),
                    TextFont { font_size: 30.0, ..default() },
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
            // Получаем текст напрямую из Children (без .get())
            let button_text = children.iter()
                .filter_map(|child| text_query.get(child).ok())
                .map(|text| text.to_string())
                .collect::<String>();

            match button_text.as_str() {
                "Играть" => {
                    next_state.set(AppState::Game);
                }
                "Выход" => {
                    exit.write(AppExit::Success);
                }
                _ => {}
            }
        }
    }
}
