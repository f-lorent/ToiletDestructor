use crate::game::Movement;
use crate::map::{GameMap, View};
use crate::player::Class::Cleaner;
use macroquad::prelude::Rect;
use macroquad::{color, shapes::draw_rectangle};
use rand::prelude::*;

const TILE_SIZE: f32 = 16.0;
const HITBOX_CATCHED: f32 = 10.0;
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
    0, 0, 0, 0, 0, 0, 0, 0, 0, 639, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 639, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 639, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 639, 639,
    639, 639, 639, 639, 639, 639, 639, 639, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 639, 639,
    639, 639, 639, 639, 639, 639, 639, 639, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0, 0,
    0, 639, 639, 639, 639, 639, 639, 639, 639, 639, 639, 639, 639, 639, 639, 639, 639, 639, 639,
    639, 639, 0, 0, 0, 0, 0, 0, 639, 639, 639, 639, 639, 639, 639, 639, 639, 639, 639, 639, 639,
    639, 639, 639, 639, 639, 639, 639, 639, 639, 639, 639, 0, 0, 0, 0, 0, 0, 639, 639, 639, 639,
    639, 639, 639, 639, 639, 639, 639, 639, 639, 639,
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
}

fn tiles_to_pixel(tiles: f32) -> f32 {
    tiles * TILE_SIZE as f32
}

fn random_tiles_cleaners() -> Position {
    let mut x: i32 = 0;
    let mut y: i32 = 0;

    let mut r = rand::rng().random_range(0..=600);

    while COLLISION[r] != 0 {
        println!("{}", COLLISION[r]);
        r = rand::rng().random_range(0..=600);
    }
    x = r as i32 % 30;
    y = r as i32 / 30 as i32;

    println!("{} | {}", x, y);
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
        match class {
            Class::Player => Caracter {
                class,
                position: Position {
                    x: 0.0,
                    y: tiles_to_pixel(15.0),
                    speed: 60.0,
                },
                moving,
            },
            Class::NPC => Caracter {
                class,
                position: Position {
                    x: 0.0,
                    y: 0.0,
                    speed: 2.0,
                },
                moving,
            },
            Class::Cleaner => Caracter {
                class,
                position: Position {
                    x: tiles_to_pixel(cleaner_pos.x),
                    y: tiles_to_pixel(cleaner_pos.y),
                    speed: 30.0,
                },
                moving,
            },
        }
    }

    pub fn get_position(&self) -> &Position {
        &self.position
    }

    pub fn cleaner_auto_moving(&self, target: &Position, current_position: &Position) -> Movement {
        let dx = target.x - current_position.x;
        let dy = target.y - current_position.y;

        let movement: Movement;

        if dx.abs() > dy.abs() {
            movement = if dx > 0.0 {
                Movement::Right
            } else {
                Movement::Left
            }
        } else {
            movement = if dy > 0.0 {
                Movement::Down
            } else {
                Movement::Up
            }
        };
        movement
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

    pub fn caracter_update(&mut self, movement: Movement, dt: f32, map: &GameMap) {
        if !self.moving {
            println!("Vous avez perdu");
            return;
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
    }

    pub fn caracter_draw(&self, view: &View) {
        let x = view.offset.x + self.position.x * view.scale;
        let y = view.offset.y + self.position.y * view.scale;
        let size = TILE_SIZE * view.scale;
        match self.class {
            Class::Player => draw_rectangle(x, y, size, size, color::BLUE),
            Class::Cleaner => draw_rectangle(x, y, size, size, color::RED),
            Class::NPC => draw_rectangle(x, y, size, size, color::BLACK),
        }
    }
}
