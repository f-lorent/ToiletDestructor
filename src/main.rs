use std::fs;

use macroquad::prelude::*;

mod game;
mod map;
mod player;
mod stopwatch;
use game::Game;
use player::Caracter;

use crate::{map::print_information, stopwatch::Stopwatch};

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

fn best_time(time: f32) {
    let contenu: String = std::fs::read_to_string("record.txt").unwrap_or_default();
    let mut record: f32 = contenu.trim().parse().unwrap_or(0.0);

    record = if time > record { time } else { record };

    match fs::write("record.txt", record.to_string()) {
        Ok(it) => it,
        _ => return,
    }
}

fn get_best_time() -> f32 {
    let contenu: String = std::fs::read_to_string("record.txt").unwrap_or_default();
    let record: f32 = contenu.trim().parse().unwrap_or(0.0);
    record
}

#[macroquad::main("Toilet Destructor")]
async fn main() -> Result<(), String> {
    let mut caracters = init()?;
    caracters.cleaners.get_class();
    let game = Game::new("assets/map_entrance.tmj").await.expect("Erreur");
    let mut stopwatch = Stopwatch::new();

    loop {
        clear_background(DARKGRAY);

        let movement = Game::get_movement();
        let dt = get_frame_time();

        if caracters.main_c.caracter_update(movement, dt, game.map()) && !caracters.cleaners.moving
        {
            caracters.cleaners.moving = true;
            stopwatch.start();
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
            let time = stopwatch.get_time();
            stopwatch.stop();
            best_time(time);

            let start = get_time();
            while get_time() - start < 5.0 {
                Game::draw_game_over(time, get_best_time());
                next_frame().await;
            }
            return Ok(());
        }

        game.draw(&[&caracters.main_c, &caracters.cleaners]);
        print_information("Casse les toilettes");
        //print_side_information(&compteur.to_string(), "");
        next_frame().await;
    }
}
