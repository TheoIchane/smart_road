use crate::config::*;
use sdl2::pixels::Color;
use sdl2::rect::{Point, Rect};
use sdl2::image::{LoadTexture};
use std::rc::Rc;
use sdl2::render::{Texture, TextureCreator, WindowCanvas};
use sdl2::video::{Window, WindowContext};
use std::cmp::{max, min};
use std::collections::{HashMap};
use crate::simulation::vehicles::{Direction, Orientation, Origin, Vehicle};
use crate::simulation::vehicles::Orientation::{DOWN, LEFT, RIGHT, UP};

pub struct Renderer<'a> {
    pub canvas: WindowCanvas,
    pub vehicles: HashMap<u32,Vehicle>,
    pub car_textures: HashMap<Orientation,Rc<Texture<'a>>>,
    pub last_vehicle_id : u32
}

impl<'a> Renderer<'a> {
    pub fn new(canvas:WindowCanvas, texture_creator: &'_ TextureCreator<WindowContext>) -> Result<Renderer<'_>, String> {
        let mut car_textures : HashMap<Orientation, Rc<Texture>> = HashMap::new();
        for orientation in [LEFT,RIGHT,UP,DOWN] {
            let path = format!("assets/CAR_{:?}.png",orientation);
            let texture: Rc<Texture> = Rc::new(texture_creator.load_texture(&path)?);
            car_textures.insert(orientation, texture.clone());
        };
        Ok(Renderer{canvas,vehicles: HashMap::new(), car_textures, last_vehicle_id: 0 })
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
            (GRID_WIDTH_PIXELS / 2 + 3 * CASE_SIZE + 1).cast_signed(),
            -1,
            GRID_WIDTH_PIXELS / 2 - 3 * CASE_SIZE,
            GRID_HEIGHT_PIXELS / 2 - 3 * CASE_SIZE,
        ))?;
        self.canvas.draw_rect(Rect::new(
            -1,
            (GRID_HEIGHT_PIXELS / 2 + 3 * CASE_SIZE + 1).cast_signed(),
            GRID_WIDTH_PIXELS / 2 - 3 * CASE_SIZE,
            GRID_HEIGHT_PIXELS / 2 - 3 * CASE_SIZE,
        ))?;
        self.canvas.draw_rect(Rect::new(
            (GRID_WIDTH_PIXELS / 2 + 3 * CASE_SIZE + 1).cast_signed(),
            (GRID_HEIGHT_PIXELS / 2 + 3 * CASE_SIZE + 1).cast_signed(),
            GRID_WIDTH_PIXELS / 2 - 3 * CASE_SIZE,
            GRID_HEIGHT_PIXELS / 2 - 3 * CASE_SIZE,
        ))?;

        self.canvas.draw_line(
            (-5, (GRID_HEIGHT_PIXELS / 2).cast_signed()),
            (
                (GRID_WIDTH_PIXELS + 5).cast_signed(),
                (GRID_HEIGHT_PIXELS / 2).cast_signed(),
            ),
        )?;
        self.canvas.draw_line(
            ((GRID_WIDTH_PIXELS / 2).cast_signed(), -5),
            (
                (GRID_WIDTH_PIXELS / 2).cast_signed(),
                (GRID_HEIGHT_PIXELS + 5 ).cast_signed(),
            ),
        )?;
        for i in 1..3 {
            self.draw_dotted_line(
                (
                    GRID_WIDTH_PIXELS.cast_signed(),
                    (GRID_HEIGHT_PIXELS / 2 + i * CASE_SIZE).cast_signed(),
                ),
                (
                    -5,
                    (GRID_HEIGHT_PIXELS / 2 + i * CASE_SIZE).cast_signed(),
                ),
            )?;
            self.draw_dotted_line(
                (
                    GRID_WIDTH_PIXELS.cast_signed(),
                    (GRID_HEIGHT_PIXELS / 2 - i * CASE_SIZE).cast_signed(),
                ),
                (
                    -5,
                    (GRID_HEIGHT_PIXELS / 2 - i * CASE_SIZE).cast_signed(),
                ),
            )?;
            self.draw_dotted_line(
                (
                    (GRID_WIDTH_PIXELS / 2 + i * CASE_SIZE).cast_signed(),
                    GRID_HEIGHT_PIXELS.cast_signed(),
                ),
                (
                    (GRID_WIDTH_PIXELS / 2 + i * CASE_SIZE).cast_signed(),
                    -5,
                ),
            )?;
            self.draw_dotted_line(
                (
                    (GRID_WIDTH_PIXELS / 2 - i * CASE_SIZE).cast_signed(),
                    GRID_HEIGHT_PIXELS.cast_signed(),
                ),
                (
                    (GRID_WIDTH_PIXELS / 2 - i  * CASE_SIZE).cast_signed(),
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

    pub fn insert_vehicle(&mut self,origin:Origin,direction:Direction) {
        self.last_vehicle_id += 1;
        let vehicle = Vehicle::new(self.last_vehicle_id,direction,origin);
        self.vehicles.insert(vehicle.id,vehicle);
    }

    pub fn draw_vehicles(&mut self) {
        let canvas = &mut self.canvas;
        let texture = &self.car_textures;
        let vehicles : Vec<Vehicle> = self.vehicles.values().cloned().collect();
        let mut to_remove : Vec<u32> = Vec::new();
        for (id, vehicle) in self.vehicles.iter_mut() {
            if vehicle.r#move(canvas,texture,&vehicles) {
                to_remove.push(*id)
            }
        }
        for id in to_remove {
            self.vehicles.remove(&id);
        }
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
