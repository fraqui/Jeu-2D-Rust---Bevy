pub mod game;
pub mod player;
pub mod map;
pub mod shop;
pub mod maps;
pub mod menu;

pub use player::Player;
pub use shop::ShopPlugin;
pub use menu::{GameState, SelectedMap};

pub fn run() {
    game::load();
}