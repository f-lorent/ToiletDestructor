use crate::map::GameMap;
use crate::player::Caracter;
use macroquad::prelude::*;

pub enum Movement {
    Left,
    Right,
    Up,
    Down,
    IDLE,
}

pub struct Game {
    map: GameMap,
}

impl Game {
    pub async fn new(map_path: &str) -> Result<Self, String> {
        let map = GameMap::new(map_path).await?;
        Ok(Self { map })
    }

    pub fn draw(&self, joueur: &Caracter, cleaner: &Caracter) {
        let view = self.map.view();
        self.map.draw(&view);
        joueur.caracter_draw(&view);
        cleaner.caracter_draw(&view);
    }

    pub fn draw_game_over(time: f32, best_time: f32) {
        clear_background(BLACK);

        let text = "Vous avez été touché ! Fin de partie";
        let font_size = 40;
        let dims = measure_text(text, None, font_size, 1.0);

        draw_text(
            text,
            (screen_width() - dims.width) / 2.0,
            (screen_height() + dims.height) / 2.0,
            font_size as f32,
            RED,
        );

        let score = format!("Vous avez survécu {:.1} s", time);
        let score_size = 30;
        let score_dims = measure_text(&score, None, score_size, 1.0);

        draw_text(
            &score,
            (screen_width() - score_dims.width) / 2.0,
            (screen_height() + dims.height) / 2.0 + 50.0,
            score_size as f32,
            WHITE,
        );

        let best = format!("Votre record est de {:.1} s", best_time);
        let best_size = 30;
        let best_dims = measure_text(&best, None, best_size, 1.0);

        draw_text(
            &best,
            (screen_width() - best_dims.width) / 2.0,
            (screen_height() + dims.height) / 2.0 + 100.0,
            best_size as f32,
            WHITE,
        );
    }

    pub fn get_movement() -> Movement {
        if is_key_down(KeyCode::Right) {
            Movement::Right
        } else if is_key_down(KeyCode::Left) {
            Movement::Left
        } else if is_key_down(KeyCode::Down) {
            Movement::Down
        } else if is_key_down(KeyCode::Up) {
            Movement::Up
        } else {
            Movement::IDLE
        }
    }

    pub fn map(&self) -> &GameMap {
        &self.map
    }
}
