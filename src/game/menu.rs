use bevy::prelude::*;

use crate::game::maps;

/// État du jeu
#[derive(States, Debug, Clone, Eq, PartialEq, Hash, Default)]
pub enum GameState {
    #[default]
    Menu,
    MapSelect,
    Playing,
}

/// Ressource pour stocker le nom de la map sélectionnée
#[derive(Resource)]
pub struct SelectedMap(pub Option<String>);

#[derive(Component)]
pub struct MenuUi;

#[derive(Component, Clone)]
pub enum MenuButtonAction {
    NewMap,
    GoToMapSelect,
    LoadExisting(String),
    BackToMenu,
}

pub fn setup_menu(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.spawn((Camera2d, MenuUi));

    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                flex_direction: FlexDirection::Column,
                ..default()
            },
            MenuUi,
        ))
        .with_children(|parent| {
            parent
                .spawn((
                    Button,
                    Node {
                        width: Val::Px(320.0),
                        height: Val::Px(60.0),
                        margin: UiRect::all(Val::Px(10.0)),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.0, 1.0, 0.0)),
                    MenuButtonAction::NewMap,
                    MenuUi,
                ))
                .with_children(|parent| {
                    parent.spawn((
                        Text::new("Nouvelle Map"),
                        TextFont {
                            font: asset_server.load("fonts/FiraSans-Bold.ttf"),
                            font_size: 40.0,
                            ..default()
                        },
                        TextColor(Color::srgb(0.0, 0.0, 0.0)),
                        MenuUi,
                    ));
                });

            parent
                .spawn((
                    Button,
                    Node {
                        width: Val::Px(320.0),
                        height: Val::Px(60.0),
                        margin: UiRect::all(Val::Px(10.0)),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.0, 0.4, 1.0)),
                    MenuButtonAction::GoToMapSelect,
                    MenuUi,
                ))
                .with_children(|parent| {
                    parent.spawn((
                        Text::new("Charger Map"),
                        TextFont {
                            font: asset_server.load("fonts/FiraSans-Bold.ttf"),
                            font_size: 40.0,
                            ..default()
                        },
                        TextColor(Color::srgb(1.0, 1.0, 1.0)),
                        MenuUi,
                    ));
                });
        });
}

pub fn setup_map_select_menu(mut commands: Commands, asset_server: Res<AssetServer>) {
    commands.spawn((Camera2d, MenuUi));

    let map_names = maps::list_saved_maps();

    commands
        .spawn((
            Node {
                width: Val::Percent(100.0),
                height: Val::Percent(100.0),
                justify_content: JustifyContent::Center,
                align_items: AlignItems::Center,
                flex_direction: FlexDirection::Column,
                ..default()
            },
            MenuUi,
        ))
        .with_children(|parent| {
            parent
                .spawn((
                    Button,
                    Node {
                        width: Val::Px(320.0),
                        height: Val::Px(60.0),
                        margin: UiRect::all(Val::Px(10.0)),
                        justify_content: JustifyContent::Center,
                        align_items: AlignItems::Center,
                        ..default()
                    },
                    BackgroundColor(Color::srgb(0.2, 0.2, 0.2)),
                    MenuButtonAction::BackToMenu,
                    MenuUi,
                ))
                .with_children(|parent| {
                    parent.spawn((
                        Text::new("Retour"),
                        TextFont {
                            font: asset_server.load("fonts/FiraSans-Bold.ttf"),
                            font_size: 40.0,
                            ..default()
                        },
                        TextColor(Color::srgb(1.0, 1.0, 1.0)),
                        MenuUi,
                    ));
                });

            if map_names.is_empty() {
                parent.spawn((
                    Text::new("Aucune map sauvegardée"),
                    TextFont {
                        font: asset_server.load("fonts/FiraSans-Bold.ttf"),
                        font_size: 32.0,
                        ..default()
                    },
                    TextColor(Color::srgb(1.0, 1.0, 1.0)),
                    MenuUi,
                ));
            } else {
                for name in map_names {
                    let label = name.clone();
                    parent
                        .spawn((
                            Button,
                            Node {
                                width: Val::Px(320.0),
                                height: Val::Px(60.0),
                                margin: UiRect::all(Val::Px(10.0)),
                                justify_content: JustifyContent::Center,
                                align_items: AlignItems::Center,
                                ..default()
                            },
                            BackgroundColor(Color::srgb(1.0, 0.55, 0.0)),
                            MenuButtonAction::LoadExisting(name),
                            MenuUi,
                        ))
                        .with_children(|parent| {
                            parent.spawn((
                                Text::new(label),
                                TextFont {
                                    font: asset_server.load("fonts/FiraSans-Bold.ttf"),
                                    font_size: 40.0,
                                    ..default()
                                },
                                TextColor(Color::srgb(0.0, 0.0, 0.0)),
                                MenuUi,
                            ));
                        });
                }
            }
        });
}

pub fn cleanup_menu(world: &mut World) {
    let entities: Vec<Entity> = world
        .query_filtered::<Entity, (With<MenuUi>, Without<ChildOf>)>()
        .iter(world)
        .collect();

    for entity in entities {
        let _ = world.despawn(entity);
    }
}

/// Système pour détecter les clics sur les boutons
pub fn menu_interaction(
    mut interaction_query: Query<
        (&Interaction, &mut BackgroundColor, &MenuButtonAction),
        (Changed<Interaction>, With<Button>),
    >,
    mut next_state: ResMut<NextState<GameState>>,
    mut selected_map: ResMut<SelectedMap>,
) {
    for (interaction, mut color, action) in &mut interaction_query {
        match *interaction {
            Interaction::Pressed => {
                match action {
                    MenuButtonAction::NewMap => {
                        selected_map.0 = None;
                        next_state.set(GameState::Playing);
                    }

                    MenuButtonAction::GoToMapSelect => {
                        next_state.set(GameState::MapSelect);
                    }
                    MenuButtonAction::LoadExisting(name) => {
                        selected_map.0 = Some(name.clone());
                        next_state.set(GameState::Playing);
                    }
                    MenuButtonAction::BackToMenu => {
                        next_state.set(GameState::Menu);
                    }
                };
            }
            Interaction::Hovered => {
                *color = Color::srgb(0.5, 0.5, 0.5).into();
            }
            Interaction::None => {
                *color = match action {
                    MenuButtonAction::NewMap => Color::srgb(0.0, 1.0, 0.0).into(),
                    MenuButtonAction::GoToMapSelect => Color::srgb(0.0, 0.4, 1.0).into(),
                    MenuButtonAction::LoadExisting(_) => Color::srgb(1.0, 0.55, 0.0).into(),
                    MenuButtonAction::BackToMenu => Color::srgb(0.2, 0.2, 0.2).into(),
                };
            }
        }
    }
}