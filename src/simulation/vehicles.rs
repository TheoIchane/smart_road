use std::cmp::PartialEq;
use std::collections::HashMap;
use std::ffi::c_int;
use std::rc::Rc;
use std::time::Instant;
use rand::Rng;
use sdl2::rect::Rect;
use sdl2::render::{Texture, WindowCanvas};
use crate::config::*;
use crate::simulation::vehicles::Direction::{AHEAD, TURN_LEFT, TURN_RIGHT};
use crate::simulation::vehicles::Orientation::{LEFT,RIGHT,UP,DOWN};
use crate::intersection::IntersectionManager;

#[derive(Debug)]
#[derive(Clone)]
pub enum Direction {
    AHEAD,
    TURN_RIGHT,
    TURN_LEFT
}

impl Direction {
    fn to_string(&self) -> String {
        match self {
            TURN_LEFT => String::from("LEFT"),
            TURN_RIGHT => String::from("RIGHT"),
            AHEAD => String::from("AHEAD"),
        }
    }
}

#[derive(Debug)]
#[derive(Clone, Eq, Hash, PartialEq)]
pub enum Origin {
    SOUTH,
    NORTH,
    WEST,
    EAST
}
#[derive(Debug)]
#[derive(Eq, Hash, PartialEq)]
#[derive(Clone)]
pub enum Orientation {
    UP,
    DOWN,
    LEFT,
    RIGHT
}
impl Orientation {
    pub fn to_string(self) -> String {
        match self {
            UP => "UP".to_string(),
            DOWN => "DOWN".to_string(),
            LEFT => "LEFT".to_string(),
            RIGHT => "RIGHT".to_string()
        }
    }
}
#[derive(Debug,Clone)]
pub struct Vehicle {
    pub id: u32,
    pub origin: Origin,
    pub direction: Direction,
    pub velocity: u16,
    pub vector: (f32,f32),
    pub break_factor: f32,
    pub orientation: Orientation,
    pub rect: Rect,
    pub spawn_time: Instant,
    pub distance_traveled: f32,
    pub engaged: bool,
}

impl PartialEq for Direction {
    fn eq(&self, other: &Self) -> bool {
        let result = self.to_string() == other.to_string();
        result
    }
}

impl Vehicle {
    pub fn new(id: u32, direction: Direction, origin: Origin) -> Self {
        let mut rng = rand::rng();
        let break_factor: f32 = rng.random_range(0.5..1.5);
        let vector : (f32,f32);
        let orientation : Orientation;
        match origin {
            Origin::NORTH => {
                vector =  DOWN_VECTOR;
                orientation = DOWN
            },
            Origin::SOUTH => {
                vector =  UP_VECTOR;
                orientation = UP
            },
            Origin::EAST => {
                vector =  LEFT_VECTOR;
                orientation = LEFT
            },
            Origin::WEST => {
                vector =  RIGHT_VECTOR;
                orientation = RIGHT
            }
        };
        let rect = Self::get_spawn(&origin, &direction, &orientation);
        let velocity : u16 = rng.random_range(1..=3) * 100;
        Self {
            id,
            vector,
            orientation,
            direction,
            origin,
            break_factor,
            rect,
            velocity,
            spawn_time: Instant::now(),
            distance_traveled: 0.0,
            engaged: false,
        }
    }

    pub fn draw(&self, canvas:&mut WindowCanvas, car_textures: &HashMap<Orientation, Rc<Texture>>) -> Result<(),String> {
        let texture = car_textures.get(&self.orientation).unwrap();
        canvas.copy(texture,None,self.rect)
    }

    /// Déplace le véhicule et retourne (a_quitté, close_call)
    /// speed_factor: 0.0 = arrêt, 1.0 = vitesse normale
    pub fn r#move(&mut self, canvas: &mut WindowCanvas, texture: &HashMap<Orientation, Rc<Texture>>, vehicles: &Vec<Vehicle>, speed_factor: f32) -> (bool, bool) {
        let mut had_close_call = false;

        if speed_factor > 0.0 {
            let (new_x, new_y, close_call) = self.check_safety_distance_with_factor(vehicles, speed_factor);
            self.rect.x = new_x;
            self.rect.y = new_y;
            had_close_call = close_call;

            // Mettre à jour la distance parcourue
            let movement = self.velocity as f32 * speed_factor / 60.0;
            self.distance_traveled += movement;
        }
        // Sinon le véhicule attend (ne bouge pas)

        // Vérifier si le véhicule a quitté la zone
        if self.rect.x < -100 || self.rect.x > (GRID_WIDTH_PIXELS + 100) as i32 ||
           self.rect.y < -100 || self.rect.y > (GRID_HEIGHT_PIXELS + 100) as i32 {
            return (true, had_close_call);
        }

        self.turn();
        self.draw(canvas, texture).unwrap();
        (false, had_close_call)
    }

    /// Filet de sécurité: vérifie la distance de sécurité immédiate
    /// La logique principale de priorité est dans IntersectionManager
    fn check_safety_distance_with_factor(&self, vehicles: &Vec<Vehicle>, speed_factor: f32) -> (c_int, c_int, bool) {
        let movement_distance = self.velocity as f32 * speed_factor / 60.0;

        // Zone de sécurité minimale pour éviter les collisions physiques
        let safety_margin = SAFETY_DISTANCE * 0.5;
        let safety_pos = Self::get_new_position(self, safety_margin);

        let dimension: (u32, u32) = match self.orientation {
            LEFT | RIGHT => (safety_margin as u32, VEHICLE_WIDTH),
            _ => (VEHICLE_WIDTH, safety_margin as u32)
        };

        let mut close_call = false;
        let close_call_distance = SAFETY_DISTANCE * 0.3;

        for vehicle in vehicles {
            if vehicle.id == self.id {
                continue;
            }

            // Vérifier collision imminente uniquement
            if Self::check_rect_collide(Rect::new(safety_pos.0, safety_pos.1, dimension.0, dimension.1), vehicle.rect) {
                // Détecter close call
                let dx = (self.rect.x - vehicle.rect.x).abs() as f32;
                let dy = (self.rect.y - vehicle.rect.y).abs() as f32;
                let distance = (dx * dx + dy * dy).sqrt();

                if distance < close_call_distance {
                    close_call = true;
                }

                // Arrêt d'urgence pour tout le monde
                return (self.rect.x, self.rect.y, close_call);
            }
        }

        let (new_x, new_y) = Self::get_new_position(self, movement_distance);
        (new_x, new_y, false)
    }

    /// Vérifie la distance de sécurité et retourne (new_x, new_y, close_call)
    fn check_safety_distance(&self, vehicles: &Vec<Vehicle>) -> (c_int, c_int, bool) {
        let safety_pos = Self::get_new_position(self, SAFETY_DISTANCE);
        let dimension: (u32, u32) = match self.orientation {
            LEFT | RIGHT => (SAFETY_DISTANCE as u32, VEHICLE_WIDTH),
            _ => (VEHICLE_WIDTH, SAFETY_DISTANCE as u32)
        };

        let mut close_call = false;
        let close_call_distance = SAFETY_DISTANCE * 0.5;

        for vehicle in vehicles {
            if vehicle.id == self.id {
                continue;
            }

            // Vérifier collision avec zone de sécurité
            if Self::check_rect_collide(Rect::new(safety_pos.0, safety_pos.1, dimension.0, dimension.1), vehicle.rect) {
                // Détecter close call (très proche)
                let dx = (self.rect.x - vehicle.rect.x).abs() as f32;
                let dy = (self.rect.y - vehicle.rect.y).abs() as f32;
                let distance = (dx * dx + dy * dy).sqrt();

                if distance < close_call_distance {
                    close_call = true;
                }

                return (self.rect.x, self.rect.y, close_call);
            }
        }

        let movement_distance = self.velocity as f32 / 60.0;
        let (new_x, new_y) = Self::get_new_position(self, movement_distance);
        (new_x, new_y, false)
    }

    fn turn(&mut self) {
        let distance_from_start : f32 = {
            match self.orientation {
                RIGHT => {
                    (self.rect.x as f32 - WEST_SPAWN.0).abs()
                },
                LEFT => {
                    (self.rect.x as f32 - EAST_SPAWN.0).abs()
                },
                UP => {
                    (self.rect.y as f32 - SOUTH_SPAWN.1).abs()
                },
                DOWN => {
                    (self.rect.y as f32 - NORTH_SPAWN.1).abs()
                }
            }
        };

        match self.direction {
            TURN_LEFT => {
                if distance_from_start >= DISTANCE_LEFT {
                    self.orientation = { match self.orientation {
                        RIGHT => UP,
                        LEFT => DOWN,
                        UP => LEFT,
                        _ => RIGHT
                    } };
                    self.direction = AHEAD;
                    self.vector = (self.vector.1,-self.vector.0);
                    (self.rect.w,self.rect.h) = (self.rect.h,self.rect.w)
                }
            },
            TURN_RIGHT => {
                if distance_from_start >= DISTANCE_RIGHT {
                    self.orientation = { match self.orientation {
                        RIGHT => DOWN,
                        LEFT => UP,
                        UP => RIGHT,
                        _ => LEFT
                    } };
                    self.direction = AHEAD;
                    self.vector = (-self.vector.1,self.vector.0);
                    (self.rect.w,self.rect.h) = (self.rect.h,self.rect.w)
                }
            },
            _ => return
        }
    }

    fn get_spawn(origin: &Origin,direction:&Direction, sens: &Orientation) -> Rect {
        let dir : [Direction; 3] = [TURN_LEFT,AHEAD,TURN_RIGHT];
        let mut p : (f32,f32);
        match origin {
            Origin::NORTH => {
                p = NORTH_SPAWN;
                p.0 = p.0 - (dir.iter().position(|x| *x == *direction).unwrap() as f32 +1.0) * CASE_SIZE as f32 + VEHICLE_OFFSET;
            },
            Origin::EAST => {
                p = EAST_SPAWN;
                p.1 = p.1 - (dir.iter().position(|x| *x == *direction).unwrap() as f32 + 1.0) * CASE_SIZE as f32 + VEHICLE_OFFSET;

            },
            Origin::SOUTH => {
                p = SOUTH_SPAWN;
                p.0 = p.0 + (dir.iter().position(|x| *x == *direction).unwrap() as f32) * CASE_SIZE as f32 + VEHICLE_OFFSET;

            },
            Origin::WEST => {
                p = WEST_SPAWN;
                p.1 = p.1 + (dir.iter().position(|x| *x == *direction).unwrap() as f32) * CASE_SIZE as f32 + VEHICLE_OFFSET;

            },
        };
        match sens {
            LEFT | RIGHT => Rect::new(p.0 as i32,p.1 as i32,VEHICLE_HEIGHT,VEHICLE_WIDTH),
            _ => Rect::new(p.0 as i32,p.1 as i32,VEHICLE_WIDTH,VEHICLE_HEIGHT)
        }


    }

    fn check_rect_collide(rect1 : Rect, rect2: Rect) -> bool {
        let (rect1_l, rect1_r, rect1_t, rect1_b) = (rect1.x, rect1.x+rect1.w, rect1.y, rect1.y+rect1.h);
        let (rect2_l, rect2_r, rect2_t, rect2_b) = (rect2.x, rect2.x+rect2.w, rect2.y, rect2.y+rect2.h);
        if rect1_l > rect2_r || rect1_r < rect2_l || rect1_t > rect2_b || rect1_b < rect2_t {
            return false
        }
        true
    }

    fn get_new_position(vehicle: &Vehicle,distance: f32) -> (c_int,c_int) {
        let new_x = vehicle.rect.x + (vehicle.vector.0 * distance) as c_int;
        let new_y = vehicle.rect.y + (vehicle.vector.1 * distance) as c_int;
        (new_x,new_y)
    }

    /// Vérifie si ce véhicule a priorité sur un autre
    /// Utilisé par le filet de sécurité pour ne pas bloquer les véhicules prioritaires
    pub fn has_priority_over(&self, other: &Vehicle) -> bool {
        // TURN_RIGHT a toujours la priorité (hors système)
        if matches!(self.direction, TURN_RIGHT) {
            return true;
        }

        // Si l'autre est TURN_RIGHT, il a priorité sur moi
        if matches!(other.direction, TURN_RIGHT) {
            return false;
        }

        // Même origine = pas de conflit, priorité par ancienneté
        if self.origin == other.origin {
            return self.spawn_time <= other.spawn_time;
        }

        // Vérifier s'il y a conflit
        if !IntersectionManager::has_conflict(&self.direction, &self.origin, &other.direction, &other.origin) {
            // Pas de conflit = pas de relation de priorité
            return true;
        }

        let relative_pos = IntersectionManager::get_relative_position(&self.origin, &other.origin);

        // Priorité à droite: si l'autre vient de ma droite, il a priorité
        if relative_pos == crate::intersection::RelativePosition::Right {
            return false;
        }

        // Face à face: priorité à l'ancienneté
        if relative_pos == crate::intersection::RelativePosition::Front {
            return self.spawn_time <= other.spawn_time;
        }

        // Sinon, j'ai la priorité (l'autre vient de ma gauche)
        true
    }

}