use crate::map::{GameMap, View};
use crate::player::Caracter;
use macroquad::prelude::*;

const TILE_SIZE: f32 = 16.0;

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
