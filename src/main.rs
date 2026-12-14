use macroquad::prelude::*;
use std::sync::Mutex;

mod game;
mod map;
mod player;
use game::Game;
use player::Caracter;

use crate::{
    game::Movement,
    map::print_information,
    player::{Position, TOILET_X, TOILET_Y, tiles_to_pixel},
};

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
    let mut is_cleaner_chasing: bool = true;

    loop {
        clear_background(DARKGRAY);

        let movement = Game::get_movement();
        let dt = get_frame_time();

        if caracters.main_c.caracter_update(movement, dt, game.map()) {
            caracters.cleaners.moving = true;
            is_cleaner_chasing = false;
        }

        if caracters.cleaners.is_cleaner_in_toilet() {
            is_cleaner_chasing = true;
        }

        let cleaner_movement: Movement = match is_cleaner_chasing {
            true => caracters
                .cleaners
                .cleaner_auto_moving(caracters.main_c.get_position()),
            false => {
                let toilet_pos: Position = Position {
                    x: tiles_to_pixel(TOILET_X),
                    y: tiles_to_pixel(TOILET_Y),
                    speed: 0.0,
                };
                caracters.cleaners.cleaner_auto_moving(&toilet_pos)
            }
        };

        caracters
            .cleaners
            .caracter_update(cleaner_movement, dt, game.map());

        if caracters
            .main_c
            .is_player_catched(caracters.cleaners.get_position())
        {
            caracters.main_c.moving = false;
        }

        game.draw(&caracters.main_c, &caracters.cleaners);
        print_information("Casse les toilettes");
        //print_side_information(&compteur.to_string(), "");
        next_frame().await;
    }
}
