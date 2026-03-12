use noise::{NoiseFn, Perlin};
use serde::{Serialize, Deserialize};
use std::fs;
use std::path::Path;
use std::time::{SystemTime, UNIX_EPOCH};

/// Types de tiles du jeu
#[derive(Clone, PartialEq)]
pub enum TileType {
    Grass,
    Water,
    Sand,
    Dirt,
    BigWater,
}

/// Map en mémoire
#[derive(Clone)]
pub struct Map {
    pub tiles: Vec<Vec<TileType>>,
    pub size: usize,
}

/// Structure pour sauvegarde JSON compressée
#[derive(Serialize, Deserialize)]
struct MapData {
    size: usize,
    tiles: Vec<(u8, u32)>, // RLE compressé
}

impl TileType {
    pub fn to_u8(&self) -> u8 {
        match self {
            TileType::Grass => 0,
            TileType::Water => 1,
            TileType::Sand => 2,
            TileType::Dirt => 3,
            TileType::BigWater => 4,
        }
    }

    pub fn from_u8(v: u8) -> Self {
        match v {
            0 => TileType::Grass,
            1 => TileType::Water,
            2 => TileType::Sand,
            3 => TileType::Dirt,
            4 => TileType::BigWater,
            _ => TileType::Grass, // valeur par défaut
        }
    }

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

impl Map {

    /// Génère une map procédurale avec une seed
    pub fn generate(size: usize, seed: u32) -> Self {
        let mut tiles = vec![vec![TileType::Grass; size]; size];
        let perlin = Perlin::new(seed);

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

        // Génération terrain avec Perlin noise
        for x in 1..size-1 {
            for y in 1..size-1 {
                let nx = x as f64;
                let ny = y as f64;

                let large = perlin.get([nx * large_scale, ny * large_scale]);
                let small = perlin.get([nx * small_scale, ny * small_scale]);

                let mut value = large * 0.75 + small * 0.25;
                value = (value + 1.0) / 2.0; // normalisation 0..1

                tiles[x][y] = match value {
                    v if v < 0.35 => TileType::Water,
                    v if v < 0.40 => TileType::Sand,
                    v if v < 0.65 => TileType::Dirt,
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

        let map = Self { tiles, size };
        println!("Map générée avec succès !");
        map
    }

    /// Sauvegarde la map compressée RLE
    pub fn save_map(&self, name: &str) {
        let folder = Path::new("maps");
        if !folder.exists() {
            fs::create_dir(folder).unwrap();
        }

        // Aplatir en 1D
        let flat_tiles: Vec<u8> = self.tiles
            .iter()
            .flat_map(|row| row.iter().map(|t| t.to_u8()))
            .collect();

        let compressed = Self::compress_tiles(&flat_tiles);

        let data = MapData {
            size: self.size,
            tiles: compressed,
        };

        let path = format!("maps/{}.json", name);
        let json = serde_json::to_string_pretty(&data).unwrap();
        fs::write(&path, json).unwrap();

        println!("Map sauvegardée avec succès : {}", name);
    }

    /// Charge une map depuis le JSON compressé
    pub fn load_map(name: &str) -> Self {
        let path = format!("maps/{}.json", name);
        let data = fs::read_to_string(&path).unwrap();
        let map_data: MapData = serde_json::from_str(&data).unwrap();

        let flat_tiles = Self::decompress_tiles(&map_data.tiles);
        let size = map_data.size;

        let mut tiles = vec![vec![TileType::Grass; size]; size];
        for y in 0..size {
            for x in 0..size {
                let index = x + y * size;
                tiles[x][y] = TileType::from_u8(flat_tiles[index]);
            }
        }

        println!("Map chargée avec succès : {}", name);
        Self { tiles, size }
    }

    /// Compression RLE 1D
    fn compress_tiles(tiles: &[u8]) -> Vec<(u8, u32)> {
        let mut result = Vec::new();
        if tiles.is_empty() { return result; }

        let mut current = tiles[0];
        let mut count = 1;

        for &tile in &tiles[1..] {
            if tile == current {
                count += 1;
            } else {
                result.push((current, count));
                current = tile;
                count = 1;
            }
        }
        result.push((current, count));
        result
    }

    /// Décompression RLE 1D
    fn decompress_tiles(data: &[(u8, u32)]) -> Vec<u8> {
        let mut tiles = Vec::new();
        for (tile, count) in data {
            for _ in 0..*count {
                tiles.push(*tile);
            }
        }
        tiles
    }

}

pub fn list_saved_maps() -> Vec<String> {
    let folder = Path::new("maps");
    if !folder.exists() {
        return Vec::new();
    }

    let mut result = Vec::new();
    let entries = match fs::read_dir(folder) {
        Ok(entries) => entries,
        Err(_) => return result,
    };

    for entry in entries.flatten() {
        let path = entry.path();
        if path.extension().and_then(|e| e.to_str()) != Some("json") {
            continue;
        }
        if let Some(stem) = path.file_stem().and_then(|s| s.to_str()) {
            result.push(stem.to_string());
        }
    }

    result.sort();
    result
}

pub fn new_map_name() -> String {
    let ts = SystemTime::now()
        .duration_since(UNIX_EPOCH)
        .unwrap_or_default()
        .as_secs();
    format!("map_{}", ts)
}