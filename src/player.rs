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

pub struct Caracter {
    class: Class,
    position: Position,
}

impl Caracter {
    pub fn new(class: Class) -> Self {
        let caracter = match class {
            Class::Player => Caracter {
                class,
                position: Position {
                    x: 0,
                    y: 0,
                    speed: 10,
                },
            },
            Class::NPC => Caracter {
                class,
                position: Position {
                    x: 0,
                    y: 0,
                    speed: 2,
                },
            },
            Class::Cleaner => Caracter {
                class,
                position: Position {
                    x: 0,
                    y: 0,
                    speed: 5,
                },
            },
        };
        caracter
    }
}
