pub mod game;
pub mod player;
pub mod map;
pub mod shop;

pub use player::Player;
pub use shop::ShopPlugin;

pub fn run() {
    game::load();
}