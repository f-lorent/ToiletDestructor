use macroquad::prelude::*;

mod game;
mod map;
mod player;
use game::Game;
use player::Caracter;

struct Player_of_the_game {
    main_c: Caracter,
    cleaners: Caracter,
}

fn init() -> Result<Player_of_the_game, String> {
    let mut caracters = Player_of_the_game {
        main_c: Caracter::new(player::Class::Player),
        cleaners: Caracter::new(player::Class::Cleaner),
    };
    Ok(caracters)
}

#[macroquad::main("Toilet Destructor")]
async fn main() -> Result<(), String> {
    let mut caracters = init()?;
    let game = Game::new("assets/map_entrance.tmj").await.expect("Erreur");

    loop {
        clear_background(DARKGRAY);

        let movement = Game::get_movement();
        let dt = get_frame_time();

        caracters.main_c.caracter_update(movement, dt, game.map());
        next_frame().await;
    }
}
