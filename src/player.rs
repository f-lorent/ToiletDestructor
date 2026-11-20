use macroquad::{color::BLUE, shapes::draw_rectangle};

use crate::map::View;

const TILE_SIZE: f32 = 16.0;

struct Position {
    x: i32,
    y: i32,
    speed: i32,
}

pub enum Class {
    Player,
    NPC,
    Cleaner,
}

pub enum Movement {
    Left,
    Right,
    Up,
    Down,
}

pub struct Caracter {
    class: Class,
    pub position: Position,
    moving: bool,
}

impl Caracter {
    pub fn new(class: Class) -> Self {
        let moving = true;
        match class {
            Class::Player => Caracter {
                class,
                position: Position {
                    x: 0,
                    y: 0,
                    speed: 10,
                },
                moving,
            },
            Class::NPC => Caracter {
                class,
                position: Position {
                    x: 0,
                    y: 0,
                    speed: 2,
                },
                moving,
            },
            Class::Cleaner => Caracter {
                class,
                position: Position {
                    x: 0,
                    y: 0,
                    speed: 5,
                },
                moving,
            },
        }
    }

    pub fn draw(&self, view: &View) {
        let x = view.offset.x + self.position.x as f32 * view.scale;
        let y = view.offset.y + self.position.y as f32 * view.scale;
        let size = TILE_SIZE * view.scale;
        draw_rectangle(x, y, size, size, BLUE);
    }

    pub fn caracter_move(caracter: &mut Caracter, movement: Movement) {
        if caracter.moving {}
    }
}
