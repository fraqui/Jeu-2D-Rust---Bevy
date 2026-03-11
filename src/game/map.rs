use bevy::prelude::*;
use noise::{NoiseFn, Perlin};

#[derive(Component, Clone, PartialEq)]
pub enum TileType {
    Grass,
    Water,
    Sand,
    Dirt,
    BigWater,
}

pub struct Map {
    pub tiles: Vec<Vec<TileType>>,
    pub size: usize,
}

impl Map {
    pub fn generate(size: usize) -> Self {
        let mut tiles = vec![vec![TileType::Grass; size]; size];

        let perlin = Perlin::new(42);

        let large_scale = 0.05;
        let small_scale = 0.15;

        // Bordure eau profonde
        for x in 0..size {
            tiles[x][0] = TileType::BigWater;
            tiles[x][size - 1] = TileType::BigWater;
        }

        for y in 0..size {
            tiles[0][y] = TileType::BigWater;
            tiles[size - 1][y] = TileType::BigWater;
        }

        // Génération terrain avec noise
        for x in 1..size-1 {
            for y in 1..size-1 {

                let nx = x as f64;
                let ny = y as f64;

                // couche principale (continents)
                let large = perlin.get([nx * large_scale, ny * large_scale]);

                // couche secondaire (détails)
                let small = perlin.get([nx * small_scale, ny * small_scale]);

                // mélange
                let mut value = large * 0.75 + small * 0.25;

                // normalisation
                value = (value + 1.0) / 2.0;

                tiles[x][y] = match value {
                    v if v < 0.35 => TileType::Water,
                    v if v < 0.40 => TileType::Sand,
                    v if v < 0.65 => TileType::Dirt,
                    v if v < 0.70 => TileType::Grass,
                    _ => TileType::Grass,
                };
            }
        }

        // Ajouter sable autour de l'eau
        for x in 1..size-1 {
            for y in 1..size-1 {

                if tiles[x][y] == TileType::Water {

                    for dx in -1..=1 {
                        for dy in -1..=1 {

                            let nx = (x as isize + dx) as usize;
                            let ny = (y as isize + dy) as usize;

                            if tiles[nx][ny] == TileType::Grass {
                                tiles[nx][ny] = TileType::Sand;
                            }
                        }
                    }

                }

            }
        }

        Self { tiles, size }
    }

}

impl TileType {
    pub fn texture_patch(&self) -> &'static str {
        match self {
            TileType::Grass => "tiles/tiny_grass.png",
            TileType::Water => "tiles/tiny_water.png",
            TileType::Sand => "tiles/tiny_sand.png",
            TileType::Dirt => "tiles/tiny_dirt.png",

            TileType::BigWater => "tiles/water.png",
        }
    }
}

pub fn loading_map(
    mut commands: Commands,
    asset_server: Res<AssetServer>,
) {

    let sprite_size = 48.0;

    let map = Map::generate(200);

    for x in 0..map.size {
        for y in 0..map.size {

            let tile = &map.tiles[x][y];
            let texture = asset_server.load(tile.texture_patch());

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
            ));

        }
    }
}