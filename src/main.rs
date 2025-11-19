extern crate core;

use std::time::Duration;

mod config;
mod render;
mod simulation;
mod input;
mod statistics;
mod intersection;

use crate::{
    config::{GRID_WIDTH_PIXELS, GRID_HEIGHT_PIXELS},
    render::Renderer,
};
use crate::input::input_listener;

pub fn main() {
    let sdl_context = sdl2::init().unwrap();
    let video_subsystem = sdl_context.video().unwrap();

    let window = video_subsystem
        .window("Smart Road Intersection", GRID_WIDTH_PIXELS, GRID_HEIGHT_PIXELS)
        .position_centered()
        .build()
        .unwrap();

    // Creating the new renderer - To print on the screen
    let canvas = window.into_canvas().build().unwrap();
    let texture_creator = canvas.texture_creator();
    let mut renderer = Renderer::new(canvas, &texture_creator).unwrap();
    let mut event_pump = sdl_context.event_pump().unwrap();

    'running: loop {
        renderer.canvas.clear();

        for event in event_pump.poll_iter() {
            match input_listener(event, &mut renderer) {
                Ok(()) => {}
                Err(_) => {
                    break 'running;
                }
            }
        }

        // Drawing the road and traffic lights
        renderer.draw().unwrap();

        renderer.canvas.present();
        std::thread::sleep(Duration::new(0, 1_000_000_000u32 / 60));
    }

    // Afficher les statistiques à la fermeture
    renderer.show_statistics();
}
