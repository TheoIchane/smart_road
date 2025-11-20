mod layout;
mod traffic;
use layout::*;
use rand::Rng;
use sdl2::event::Event;
use sdl2::image::LoadTexture;
use sdl2::keyboard::Keycode;
use sdl2::pixels::Color;
use std::time::Duration;
use traffic::*;

fn main() {
    let sdl_context = sdl2::init().unwrap();
    let video_subsystem = sdl_context.video().unwrap();

    let window = video_subsystem
        .window("smart-road", 800, 800)
        .position_centered()
        .build()
        .unwrap();
    let mut canvas = window.into_canvas().build().unwrap();

    canvas.set_draw_color(Color::WHITE);
    let (width, height) = canvas.output_size().unwrap();
    canvas.clear();
    canvas.present();
    let mut event_pump = sdl_context.event_pump().unwrap();
    let mut rng = rand::thread_rng();
    let mut smart_road = SmartRoad::new();
    let texture_creator = canvas.texture_creator();
    let mut last_spawn_time = std::time::Instant::now();
    let spawn_cooldown = Duration::from_millis(300);

    // Charger les 4 textures de voitures
    let car_up = texture_creator.load_texture("assets/CAR_UP.png").unwrap();
    let car_down = texture_creator.load_texture("assets/CAR_DOWN.png").unwrap();
    let car_left = texture_creator.load_texture("assets/CAR_LEFT.png").unwrap();
    let car_right = texture_creator.load_texture("assets/CAR_RIGHT.png").unwrap();
    let city_texture_creator = canvas.texture_creator();
    let city_texture = city_texture_creator
        .load_texture("assets/city.png")
        .unwrap();

    let ttf_context = sdl2::ttf::init().unwrap();
    let exp_font = ttf_context
        .load_font(std::path::Path::new("assets/expressway.otf"), 150)
        .unwrap();
    let mut is_stats = false;
    let mut stats = Stats::new();
    'running: loop {
        for event in event_pump.poll_iter() {
            match event {
                Event::Quit { .. }
                | Event::KeyDown {
                    keycode: Some(Keycode::Escape),
                    ..
                } => {
                    if is_stats {
                        break 'running;
                    } else {
                        is_stats = true;
                        stats = smart_road.stats();
                    }
                }
                Event::KeyDown {
                    keycode: Some(Keycode::Up),
                    ..
                } => {
                    if last_spawn_time.elapsed() >= spawn_cooldown {
                        smart_road.add_vehicle(Vehicle::new(
                            width,
                            height,
                            rng.gen(),
                            Direction::North,
                            rng.gen(),
                        ));
                        last_spawn_time = std::time::Instant::now();
                    }
                }
                Event::KeyDown {
                    keycode: Some(Keycode::Down),
                    ..
                } => {
                    if last_spawn_time.elapsed() >= spawn_cooldown {
                        smart_road.add_vehicle(Vehicle::new(
                            width,
                            height,
                            rng.gen(),
                            Direction::South,
                            rng.gen(),
                        ));
                        last_spawn_time = std::time::Instant::now();
                    }
                }
                Event::KeyDown {
                    keycode: Some(Keycode::Right),
                    ..
                } => {
                    if last_spawn_time.elapsed() >= spawn_cooldown {
                        smart_road.add_vehicle(Vehicle::new(
                            width,
                            height,
                            rng.gen(),
                            Direction::East,
                            rng.gen(),
                        ));
                        last_spawn_time = std::time::Instant::now();
                    }
                }
                Event::KeyDown {
                    keycode: Some(Keycode::Left),
                    ..
                } => {
                    if last_spawn_time.elapsed() >= spawn_cooldown {
                        smart_road.add_vehicle(Vehicle::new(
                            width,
                            height,
                            rng.gen(),
                            Direction::West,
                            rng.gen(),
                        ));
                        last_spawn_time = std::time::Instant::now();
                    }
                }
                Event::KeyDown {
                    keycode: Some(Keycode::R),
                    ..
                } => {
                    if last_spawn_time.elapsed() >= spawn_cooldown {
                        smart_road.add_vehicle(Vehicle::new(
                            width,
                            height,
                            rng.gen(),
                            rng.gen(),
                            rng.gen(),
                        ));
                        last_spawn_time = std::time::Instant::now();
                    }
                }
                _ => {}
            }
        }
        if is_stats {
            stats_layout(&mut canvas, stats, &exp_font, &city_texture);
        } else {
            update_layout(&mut canvas, &city_texture);
            smart_road.regulate(&mut canvas, &car_up, &car_down, &car_left, &car_right);
        }
        canvas.present();
        std::thread::sleep(Duration::from_millis(100));
    }
}
