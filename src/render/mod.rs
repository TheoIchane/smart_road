use crate::config::*;
use sdl2::pixels::Color;
use sdl2::rect::{Point, Rect};
use sdl2::image::LoadTexture;
use std::rc::Rc;
use sdl2::render::{Texture, TextureCreator, WindowCanvas};
use sdl2::video::WindowContext;
use std::cmp::{max, min};
use std::collections::HashMap;
use crate::simulation::vehicles::{Direction, Orientation, Origin, Vehicle};
use crate::simulation::vehicles::Orientation::{DOWN, LEFT, RIGHT, UP};
use crate::statistics::Statistics;
use crate::intersection::IntersectionManager;

pub struct Renderer<'a> {
    pub canvas: WindowCanvas,
    pub vehicles: HashMap<u32,Vehicle>,
    pub car_textures: HashMap<Orientation,Rc<Texture<'a>>>,
    pub last_vehicle_id: u32,
    pub statistics: Statistics,
    pub intersection_manager: IntersectionManager,
}

impl<'a> Renderer<'a> {
    pub fn new(canvas:WindowCanvas, texture_creator: &'_ TextureCreator<WindowContext>) -> Result<Renderer<'_>, String> {
        let mut car_textures : HashMap<Orientation, Rc<Texture>> = HashMap::new();
        for orientation in [LEFT,RIGHT,UP,DOWN] {
            let path = format!("assets/CAR_{:?}.png",orientation);
            let texture: Rc<Texture> = Rc::new(texture_creator.load_texture(&path)?);
            car_textures.insert(orientation, texture.clone());
        };
        Ok(Renderer {
            canvas,
            vehicles: HashMap::new(),
            car_textures,
            last_vehicle_id: 0,
            statistics: Statistics::new(),
            intersection_manager: IntersectionManager::new(),
        })
    }
    //Only for straight line
    fn draw_dotted_line(&mut self, start: (i32, i32), end: (i32, i32)) -> Result<(), String> {
        self.canvas.set_draw_color(Color::WHITE);
        match start.0 == end.0 {
            true => {
                let x = start.0;
                let mut min = min(start.1, end.1);
                let max = max(start.1, end.1);
                let mut i = min + 10;
                while i < max {
                    self.canvas
                        .draw_line(Point::new(x, min), Point::new(x, i))?;
                    (min, i) = (i + 10, i + 20)
                }
                if min < max {
                    self.canvas
                        .draw_line(Point::new(x, min), Point::new(x, max))?;
                }
                Ok(())
            }
            false => {
                let y = start.1;
                let mut min = min(start.0, end.0);
                let max = max(start.0, end.0);
                let mut i = min + 10;
                while i < max {
                    self.canvas
                        .draw_line(Point::new(min, y), Point::new(i, y))?;
                    (min, i) = (i + 10, i + 20)
                }
                if min < max {
                    self.canvas
                        .draw_line(Point::new(min, y), Point::new(max, y))?;
                }
                Ok(())
            }
        }
    }

    fn init_map(&mut self) -> Result<(), String> {
        self.canvas.set_draw_color(Color::BLACK);
        self.canvas.clear();

        self.canvas.set_draw_color(Color::GREY);

        self.canvas.draw_rect(Rect::new(
            -1,
            -1,
            GRID_WIDTH_PIXELS / 2 - 3 * CASE_SIZE,
            GRID_HEIGHT_PIXELS / 2 - 3 * CASE_SIZE,
        ))?;
        self.canvas.draw_rect(Rect::new(
            (GRID_WIDTH_PIXELS / 2 + 3 * CASE_SIZE + 1) as i32,
            -1,
            GRID_WIDTH_PIXELS / 2 - 3 * CASE_SIZE,
            GRID_HEIGHT_PIXELS / 2 - 3 * CASE_SIZE,
        ))?;
        self.canvas.draw_rect(Rect::new(
            -1,
            (GRID_HEIGHT_PIXELS / 2 + 3 * CASE_SIZE + 1) as i32,
            GRID_WIDTH_PIXELS / 2 - 3 * CASE_SIZE,
            GRID_HEIGHT_PIXELS / 2 - 3 * CASE_SIZE,
        ))?;
        self.canvas.draw_rect(Rect::new(
            (GRID_WIDTH_PIXELS / 2 + 3 * CASE_SIZE + 1) as i32,
            (GRID_HEIGHT_PIXELS / 2 + 3 * CASE_SIZE + 1) as i32,
            GRID_WIDTH_PIXELS / 2 - 3 * CASE_SIZE,
            GRID_HEIGHT_PIXELS / 2 - 3 * CASE_SIZE,
        ))?;

        self.canvas.draw_line(
            (-5, (GRID_HEIGHT_PIXELS / 2) as i32),
            (
                (GRID_WIDTH_PIXELS + 5) as i32,
                (GRID_HEIGHT_PIXELS / 2) as i32,
            ),
        )?;
        self.canvas.draw_line(
            ((GRID_WIDTH_PIXELS / 2) as i32, -5),
            (
                (GRID_WIDTH_PIXELS / 2) as i32,
                (GRID_HEIGHT_PIXELS + 5 ) as i32,
            ),
        )?;
        for i in 1..3 {
            self.draw_dotted_line(
                (
                    GRID_WIDTH_PIXELS as i32,
                    (GRID_HEIGHT_PIXELS / 2 + i * CASE_SIZE) as i32,
                ),
                (
                    -5,
                    (GRID_HEIGHT_PIXELS / 2 + i * CASE_SIZE) as i32,
                ),
            )?;
            self.draw_dotted_line(
                (
                    GRID_WIDTH_PIXELS as i32,
                    (GRID_HEIGHT_PIXELS / 2 - i * CASE_SIZE) as i32,
                ),
                (
                    -5,
                    (GRID_HEIGHT_PIXELS / 2 - i * CASE_SIZE) as i32,
                ),
            )?;
            self.draw_dotted_line(
                (
                    (GRID_WIDTH_PIXELS / 2 + i * CASE_SIZE) as i32,
                    GRID_HEIGHT_PIXELS as i32,
                ),
                (
                    (GRID_WIDTH_PIXELS / 2 + i * CASE_SIZE) as i32,
                    -5,
                ),
            )?;
            self.draw_dotted_line(
                (
                    (GRID_WIDTH_PIXELS / 2 - i * CASE_SIZE) as i32,
                    GRID_HEIGHT_PIXELS as i32,
                ),
                (
                    (GRID_WIDTH_PIXELS / 2 - i  * CASE_SIZE) as i32,
                    -5,
                ),
            )?;
        }

        Ok(())
    }
    pub fn draw(&mut self) -> Result<(), String> {
        self.init_map()?;
        //println!("{:?}",self.vehicles);
        self.draw_vehicles();
        Ok(())
    }

    //Vehicles

    /// Vérifie si le spawn point est libre (anti-spam)
    pub fn is_spawn_free(&self, origin: &Origin, direction: &Direction) -> bool {
        let test_vehicle = Vehicle::new(0, direction.clone(), origin.clone());
        let spawn_rect = test_vehicle.rect;

        // Vérifier qu'aucun véhicule n'est trop proche du spawn
        for vehicle in self.vehicles.values() {
            let dx = (vehicle.rect.x - spawn_rect.x).abs();
            let dy = (vehicle.rect.y - spawn_rect.y).abs();
            let distance = ((dx * dx + dy * dy) as f32).sqrt();

            if distance < SAFETY_DISTANCE * 2.0 {
                return false;
            }
        }
        true
    }

    pub fn insert_vehicle(&mut self, origin: Origin, direction: Direction) -> bool {
        // Anti-spam: vérifier que le spawn est libre
        if !self.is_spawn_free(&origin, &direction) {
            return false;
        }

        self.last_vehicle_id += 1;
        let vehicle = Vehicle::new(self.last_vehicle_id, direction, origin);

        // Enregistrer les statistiques
        self.statistics.vehicle_spawned(vehicle.velocity);

        self.vehicles.insert(vehicle.id, vehicle);
        true
    }

    pub fn draw_vehicles(&mut self) {
        let vehicles_snapshot: Vec<Vehicle> = self.vehicles.values().cloned().collect();
        let vehicles_map: HashMap<u32, Vehicle> = self.vehicles.clone();
        let mut to_remove: Vec<u32> = Vec::new();
        let mut close_calls_count = 0;
        let mut passed_vehicles: Vec<(u32, f32)> = Vec::new();

        // D'abord, collecter les véhicules à engager
        let to_engage: Vec<(u32, bool, Origin)> = self.vehicles.iter()
            .filter_map(|(id, vehicle)| {
                let in_intersection = crate::intersection::IntersectionManager::is_in_intersection(&vehicle.rect);
                if in_intersection && !vehicle.engaged {
                    let is_turn_left = matches!(vehicle.direction, Direction::TURN_LEFT);
                    Some((*id, is_turn_left, vehicle.origin.clone()))
                } else {
                    None
                }
            })
            .collect();

        // Puis les engager (dans Vehicle et IntersectionManager)
        for (id, is_turn_left, origin) in to_engage {
            if let Some(vehicle) = self.vehicles.get_mut(&id) {
                vehicle.engaged = true;
            }
            self.intersection_manager.set_engaged(id);
            if is_turn_left {
                self.intersection_manager.register_turn_left(origin, id);
            }
        }

        for (id, vehicle) in self.vehicles.iter_mut() {
            // Calculer le facteur de vitesse basé sur les autres véhicules
            let other_vehicles: HashMap<u32, Vehicle> = vehicles_map.iter()
                .filter(|(vid, _)| **vid != *id)
                .map(|(vid, v)| (*vid, v.clone()))
                .collect();

            let speed_factor = self.intersection_manager.get_speed_factor(vehicle, &other_vehicles);

            let (exited, had_close_call) = vehicle.r#move(
                &mut self.canvas,
                &self.car_textures,
                &vehicles_snapshot,
                speed_factor
            );

            if had_close_call {
                close_calls_count += 1;
            }

            if exited {
                // Calculer le temps de traversée
                let crossing_time = vehicle.spawn_time.elapsed().as_secs_f32();
                passed_vehicles.push((*id, crossing_time));
                to_remove.push(*id);
            } else {
                // Mettre à jour les zones réservées
                self.intersection_manager.reserve_zones(*id, &vehicle.rect);
            }
        }

        // Enregistrer les close calls
        for _ in 0..close_calls_count {
            self.statistics.record_close_call();
        }

        // Enregistrer les véhicules passés
        for (id, crossing_time) in passed_vehicles {
            self.statistics.vehicle_passed(crossing_time);
            self.intersection_manager.release_zones(id);
        }

        for id in to_remove {
            self.vehicles.remove(&id);
        }
    }

    /// Affiche les statistiques
    pub fn show_statistics(&self) {
        self.statistics.display();
    }


    // Debug method to print the lane's vehicles
    // pub fn _print_debug_info(&self) {
    //     let (up, bottom, left, right) = self.lanes.get_lane_counts();
    //     println!(
    //         "Vehicle counts - Up: {}, Bottom: {}, Left: {}, Right: {}",
    //         up, bottom, left, right
    //     );
    // }
}
