use macroquad::prelude::*;

mod game;
mod map;
mod player;
use game::Game;
use player::Caracter;

use crate::map::print_information;

struct PlayerOfTheGame {
    main_c: Caracter,
    cleaners: Caracter,
}

fn init() -> Result<PlayerOfTheGame, String> {
    let caracters = PlayerOfTheGame {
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

        if caracters.main_c.caracter_update(movement, dt, game.map()) {
            caracters.cleaners.moving = true;
        }

        let cleaner_movement = caracters
            .cleaners
            .cleaner_auto_moving(caracters.main_c.get_position());

        caracters
            .cleaners
            .caracter_update(cleaner_movement, dt, game.map());

        if caracters
            .main_c
            .is_player_catched(caracters.cleaners.get_position())
        {
            caracters.main_c.moving = false;
            let start = get_time();
            while get_time() - start < 2.0 {
                Game::draw_game_over();
                next_frame().await;
            }
            return Ok(());
        }

        game.draw(&caracters.main_c, &caracters.cleaners);
        print_information("Casse les toilettes");
        //print_side_information(&compteur.to_string(), "");
        next_frame().await;
    }
}
