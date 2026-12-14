use std::thread::sleep;
use std::time::Duration;

use crate::game::Movement;
use crate::map::{GameMap, View};
use macroquad::prelude::{
    DrawTextureParams, FilterMode, Rect, Texture2D, WHITE, draw_texture_ex, load_texture, vec2,
};
use rand::prelude::*;

const TILE_SIZE: f32 = 16.0;
const HITBOX_CATCHED: f32 = 10.0;
pub const TOILET_X: f32 = 29.0;
pub const TOILET_Y: f32 = 3.0;
const TOILET_RANGE: f32 = 32.0;
const COLLISION: [u32; 600] = [
    639, 639, 639, 639, 639, 639, 0, 0, 639, 639, 639, 639, 639, 639, 639, 639, 639, 639, 639, 639,
    639, 639, 639, 639, 639, 639, 639, 639, 639, 639, 639, 0, 0, 0, 0, 639, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 639, 0, 0, 0, 0, 0, 0, 0, 0, 639, 0, 0, 0, 0, 639, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 639, 0, 0, 0, 0, 0, 0, 0, 0, 639, 0, 0, 0, 0, 639, 0, 0, 639, 639, 639,
    639, 639, 0, 0, 639, 0, 0, 0, 0, 0, 639, 0, 0, 0, 0, 0, 0, 0, 0, 639, 0, 0, 0, 0, 639, 0, 0,
    639, 0, 0, 0, 0, 0, 0, 639, 0, 0, 0, 0, 0, 639, 0, 0, 639, 639, 639, 639, 639, 639, 639, 0, 0,
    0, 0, 0, 0, 0, 639, 0, 0, 0, 0, 0, 0, 639, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 639, 0, 0,
    0, 0, 0, 0, 0, 639, 0, 0, 0, 0, 0, 0, 639, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 639, 639,
    639, 639, 639, 639, 0, 0, 639, 639, 639, 639, 639, 639, 639, 639, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 639, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 639, 639, 639,
    639, 639, 639, 639, 639, 639, 639, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    582, 582, 582, 582, 582, 582, 582, 582, 582, 639, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 582, 582, 582, 582, 582, 582, 582, 582, 582, 639, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 582, 582, 582, 582, 582, 582, 582, 582, 582, 639, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 639, 639, 639, 639, 639, 639, 639, 639, 639, 639,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 639, 639, 639, 639, 639, 639, 639, 639, 639, 639, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 639, 639, 639, 639, 639, 639, 639, 639,
    639, 639, 639, 639, 639, 639, 639, 639, 639, 639, 639, 639, 0, 0, 0, 0, 0, 0, 639, 639, 639,
    639, 639, 639, 639, 639, 639, 639, 639, 639, 639, 639, 639, 639, 639, 639, 639, 639, 639, 639,
    639, 639, 0, 0, 0, 0, 0, 0, 639, 639, 639, 639, 639, 639, 639, 639, 639, 639, 639, 639, 639,
    639,
];

pub struct Position {
    pub x: f32,
    pub y: f32,
    pub speed: f32,
}

pub enum Class {
    Player,
    NPC,
    Cleaner,
}

pub struct Caracter {
    class: Class,
    pub position: Position,
    pub moving: bool,
    texture: Texture2D,
    last_position: Position,
}

pub fn tiles_to_pixel(tiles: f32) -> f32 {
    tiles * TILE_SIZE as f32
}

fn random_tiles_cleaners() -> Position {
    let mut x: i32 = 0;
    let mut y: i32 = 0;

    let mut r = rand::rng().random_range(0..=600);

    while COLLISION[r] != 0 {
        r = rand::rng().random_range(0..=600);
    }
    x = r as i32 % 30;
    y = r as i32 / 30 as i32;

    Position {
        x: x as f32,
        y: y as f32,
        speed: 0.0,
    }
}

impl Caracter {
    pub fn new(class: Class) -> Self {
        let moving = true;
        let cleaner_pos = random_tiles_cleaners();
        let last_position: Position = Position {
            x: 0.0,
            y: 0.0,
            speed: 0.0,
        };

        let bytes: &[u8] = match class {
            Class::Player => include_bytes!("../assets/bob.png"),
            Class::NPC => include_bytes!("../assets/adam.png"),
            Class::Cleaner => include_bytes!("../assets/adam.png"),
        };
        let texture = Texture2D::from_file_with_format(bytes, None);
        texture.set_filter(FilterMode::Nearest);

        match class {
            Class::Player => Caracter {
                class,
                position: Position {
                    x: 0.0,
                    y: tiles_to_pixel(15.0),
                    speed: 100.0,
                },
                moving,
                texture,
                last_position,
            },
            Class::NPC => Caracter {
                class,
                position: Position {
                    x: 0.0,
                    y: 0.0,
                    speed: 2.0,
                },
                moving,
                texture,
                last_position,
            },
            Class::Cleaner => Caracter {
                class,
                position: Position {
                    x: tiles_to_pixel(cleaner_pos.x),
                    y: tiles_to_pixel(cleaner_pos.y),
                    speed: 80.0,
                },
                moving: false,
                texture,
                last_position,
            },
        }
    }

    pub fn get_position(&self) -> &Position {
        &self.position
    }

    pub fn cleaner_auto_moving(&mut self, target: &Position) -> Movement {
        let dx = target.x - self.position.x;
        let dy = target.y - self.position.y;

        let horizontal = if dx > 0.0 {
            Movement::Right
        } else {
            Movement::Left
        };
        let vertical = if dy > 0.0 {
            Movement::Down
        } else {
            Movement::Up
        };

        let blocked =
            self.last_position.x == self.position.x && self.last_position.y == self.position.y;

        self.last_position.x = self.position.x;
        self.last_position.y = self.position.y;

        let prefer_horizontal = dx.abs() > dy.abs();

        let go_horizontal = if blocked {
            !prefer_horizontal
        } else {
            prefer_horizontal
        };

        if go_horizontal { horizontal } else { vertical }
    }

    pub fn is_cleaner_in_toilet(&self) -> bool {
        let norm =
            ((TOILET_X - self.position.x).powi(2) + (TOILET_Y - self.position.y).powi(2)).sqrt();
        if norm < TOILET_RANGE { true } else { false }
    }

    pub fn is_player_catched(&self, cleaner: &Position) -> bool {
        let norm =
            ((cleaner.x - self.position.x).powi(2) + (cleaner.y - self.position.y).powi(2)).sqrt();
        if norm < HITBOX_CATCHED { true } else { false }
    }

    fn hitbox(&self, x: f32, y: f32) -> Rect {
        let margin = 1.0;
        Rect::new(
            x + margin,
            y + margin,
            TILE_SIZE - 2.0 * margin,
            TILE_SIZE - 2.0 * margin,
        )
    }

    pub fn caracter_update(&mut self, movement: Movement, dt: f32, map: &GameMap) -> bool {
        if !self.moving {
            return false;
        }

        let step = self.position.speed * dt;
        let (dx, dy) = match movement {
            Movement::Up => (0.0, -step),
            Movement::Down => (0.0, step),
            Movement::Left => (-step, 0.0),
            Movement::Right => (step, 0.0),
            Movement::IDLE => (0.0, 0.0),
        };

        let new_x = self.position.x + dx;
        if !map.is_blocked(self.hitbox(new_x, self.position.y)) {
            self.position.x = new_x;
        }

        let new_y = self.position.y + dy;
        if !map.is_blocked(self.hitbox(self.position.x, new_y)) {
            self.position.y = new_y;
        }

        let norm = ((tiles_to_pixel(TOILET_X) - self.position.x).powi(2)
            + (tiles_to_pixel(TOILET_Y) - self.position.y).powi(2))
        .sqrt();

        if norm < TOILET_RANGE { true } else { false }
    }

    pub fn caracter_draw(&self, view: &View) {
        let x = view.offset.x + self.position.x * view.scale;
        let y = view.offset.y + self.position.y * view.scale;

        let w = TILE_SIZE * view.scale;
        let h = TILE_SIZE * 2.0 * view.scale;

        draw_texture_ex(
            &self.texture,
            x,
            y - TILE_SIZE * view.scale,
            WHITE,
            DrawTextureParams {
                dest_size: Some(vec2(w, h)),
                ..Default::default()
            },
        );
    }
}
