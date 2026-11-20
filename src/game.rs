use crate::map::{GameMap, View};
use crate::player::Caracter;
use macroquad::prelude::*;

const TILE_SIZE: f32 = 16.0;

pub struct Game {
    map: GameMap,
}

impl Game {
    pub async fn new(map_path: &str) -> Result<Self, String> {
        let map = GameMap::new(map_path).await?;
        Ok(Self { map })
    }

    pub fn draw(&self, caracters: &[Caracter]) {
        let view = self.map.view(); // calculé une seule fois
        self.map.draw(&view);

        for c in caracters {
            c.draw(&view);
        }
    }
}
