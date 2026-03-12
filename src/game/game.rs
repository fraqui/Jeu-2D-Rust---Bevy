use bevy::prelude::*;

use crate::game::map::loading_map;
use crate::game::menu::{cleanup_menu, menu_interaction, setup_map_select_menu, setup_menu};
use crate::game::player::camera_follow;
use crate::game::player::player_movement;
use crate::game::player::create_player;

use crate::game::Player;
use crate::game::ShopPlugin;
use crate::game::{GameState, SelectedMap};

#[derive(Component)]
struct CoordText;

pub fn load() {
    println!("Chargement du game...");
    App::new()
        .add_plugins(DefaultPlugins)
        .add_plugins(ShopPlugin)
        .init_state::<GameState>()
        .insert_resource(SelectedMap(None))
        .add_systems(OnEnter(GameState::Menu), setup_menu)
        .add_systems(OnExit(GameState::Menu), cleanup_menu)
        .add_systems(OnEnter(GameState::MapSelect), setup_map_select_menu)
        .add_systems(OnExit(GameState::MapSelect), cleanup_menu)
        .add_systems(
            Update,
            menu_interaction.run_if(in_state(GameState::Menu).or(in_state(GameState::MapSelect))),
        )
        .add_systems(OnEnter(GameState::Playing), (setup_playing, loading_map))
        .add_systems(
            Update,
            (player_movement, camera_follow, update_coords).run_if(in_state(GameState::Playing)),
        )
        .run();

}

fn setup_playing(mut commands: Commands, asset_server: Res<AssetServer>) {
    println!("Lancement du modules de démarrage...");

    // Camera
    commands.spawn(Camera2d);

    commands.spawn((
        CoordText,
        Text::new("X: 0 Y: 0"),
        TextFont {
            font: asset_server.load("fonts/FiraSans-Bold.ttf"),
            font_size: 24.0,
            ..default()
        },
        TextColor(Color::WHITE),
        Node {
            position_type: PositionType::Absolute,
            top: Val::Px(10.0),
            right: Val::Px(10.0),
            ..default()
        },
    ));
    
    create_player(&mut commands, &asset_server);
}

fn update_coords(
    player_query: Query<&Transform, With<Player>>,
    mut text_query: Query<&mut Text, With<CoordText>>,
) {
    let transform = player_query.single().unwrap();
    let mut text = text_query.single_mut().unwrap();

    text.0 = format!(
        "X: {:.0}  Y: {:.0}",
        transform.translation.x,
        transform.translation.y
    );
}