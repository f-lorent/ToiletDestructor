use macroquad::prelude::*;

mod map;
mod player;
use map::GameMap;

use crate::player::Caracter;

fn init() {
    let mut cleaners = Vec::<Caracter>::new();

    let pocholles = Caracter::new(player::Class::Player);
    for i in 0..1 {
        cleaners.push(Caracter::new(player::Class::Cleaner));
    }
}

#[macroquad::main("Toilet Destructor")]
async fn main() {
    let game_map = GameMap::new("assets/map_entrance.tmj")
        .await
        .expect("Erreur");

    loop {
        clear_background(DARKGRAY);

        let scale = (screen_height() / game_map.height).min(screen_width() / game_map.width);
        let offset_x = (screen_width() - game_map.width * scale) / 2.0;
        let offset_y = (screen_height() - game_map.height * scale) / 2.0;

        game_map.draw(scale, offset_x, offset_y);
        next_frame().await;
    }
}
