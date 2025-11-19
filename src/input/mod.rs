use rand::{Rng};
use sdl2::event::Event;
use sdl2::keyboard::Keycode;
use crate::render::Renderer;
use crate::simulation::vehicles::Direction::{AHEAD, TURN_LEFT, TURN_RIGHT};
use crate::simulation::vehicles::{Direction, Origin};
use crate::simulation::vehicles::Origin::{EAST, NORTH, SOUTH, WEST};

pub fn input_listener(event: Event, renderer: &mut Renderer) -> Result<(),String> {
    match event {
        Event::Quit { .. }
        | Event::KeyDown {
            keycode: Some(Keycode::Escape),
            ..
        } => Err("Program end".to_string()),
        // Listening for the DOWN keypress
        Event::KeyDown {
            keycode: Some(Keycode::Down),
            ..
        } => {
            println!("Down arrow pressed");
            renderer.insert_vehicle(NORTH, AHEAD);

            Ok(())
        }

        // Listening for the UP keypress
        Event::KeyDown {
            keycode: Some(Keycode::Up),
            ..
        } => {
            // println!("Up arrow pressed");
            renderer.insert_vehicle(SOUTH, AHEAD);

            Ok(())
        }

        // Listening for the LEFT keypress
        Event::KeyDown {
            keycode: Some(Keycode::Left),
            ..
        } => {
            // println!("Left arrow pressed");
        renderer.insert_vehicle(EAST, AHEAD);

            Ok(())
        }

        // Listening for the RIGHT keypress
        Event::KeyDown {
            keycode: Some(Keycode::Right),
            ..
        } => {
            // println!("Right arrow pressed");
            renderer.insert_vehicle(WEST, AHEAD);

            Ok(())
        }

        Event::KeyDown {
            keycode: Some(Keycode::R),
            ..
        } => {
            // println!("Right arrow pressed");
            let mut rng = rand::rng();
            let dir : Direction;
            let ori : Origin;
            match rng.random_range(0..4) { 
                0 => ori = SOUTH,
                1 => ori = NORTH,
                2 => ori = EAST,
                _ => ori = WEST,
            }
            match rng.random_range(0..3) {
                0 => dir = TURN_RIGHT,
                1 => dir = TURN_LEFT,
                _ => dir = AHEAD,
            }
            renderer.insert_vehicle(ori, dir);

            Ok(())
        }
        _ => Ok(()),
    }
}