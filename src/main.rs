use macroquad::prelude::*;

mod game;
mod map;
mod player;
use game::Game;

use crate::player::Caracter;

fn init() -> Result<Vec<Vec<Caracter>>, String> {
    let mut caracters: Vec<Vec<Caracter>> = Vec::new();

    let mut main_c = Vec::<Caracter>::new();
    let mut cleaners = Vec::<Caracter>::new();

    main_c.push(Caracter::new(player::Class::Player));
    for i in 0..1 {
        cleaners.push(Caracter::new(player::Class::Cleaner));
    }

    caracters.push(main_c);
    caracters.push(cleaners);
    Ok(caracters)
}

#[macroquad::main("Toilet Destructor")]
async fn main() -> Result<(), String> {
    let caracters = init()?;
    let game = Game::new("assets/map_entrance.tmj").await.expect("Erreur");

    loop {
        clear_background(DARKGRAY);
        if let Some(group) = caracters.get(0) {
            game.draw(group);
        };
        next_frame().await;
    }
}
