use bevy::prelude::*;
use crate::game::maps::{self, Map, TileType};
use crate::game::SelectedMap;

pub fn loading_map(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
    selected_map: Res<SelectedMap>,
) {
    let sprite_size = 48.0;

    let map = match selected_map.0.as_deref() {
        Some(name) => Map::load_map(name),
        None => {
            let name = maps::new_map_name();
            let map = Map::generate(200, 42);
            map.save_map(&name);
            map
        }
    };

    // Précharger toutes les textures possibles
    let grass_handle = asset_server.load("tiles/tiny_grass.png");
    let water_handle = asset_server.load("tiles/tiny_water.png");
    let sand_handle = asset_server.load("tiles/tiny_sand.png");
    let dirt_handle  = asset_server.load("tiles/tiny_dirt.png");
    let bigwater_handle = asset_server.load("tiles/water.png");

    for x in 0..map.size {
        for y in 0..map.size {
            let tile = &map.tiles[x][y];

            // Assigner le handle préchargé
            let texture = match tile {
                TileType::Grass => &grass_handle,
                TileType::Water => &water_handle,
                TileType::Sand  => &sand_handle,
                TileType::Dirt  => &dirt_handle,
                TileType::BigWater => &bigwater_handle,
            };

            commands.spawn((
                Sprite {
                    image: texture.clone(),
                    custom_size: Some(Vec2::new(sprite_size, sprite_size)),
                    ..default()
                },
                Transform::from_xyz(
                    x as f32 * sprite_size,
                    y as f32 * sprite_size,
                    0.0,
                ),
                GlobalTransform::default(),
            ));
        }
    }

    println!("Map affichée dans Bevy !");
}