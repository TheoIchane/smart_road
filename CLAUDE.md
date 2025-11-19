# CLAUDE.md

This file provides guidance to Claude Code (claude.ai/code) when working with code in this repository.

## Build & Run Commands

```bash
# Build
cargo build

# Run
cargo run

# Build release
cargo build --release
```

**Note**: Requires SDL2 library installed on the system (`brew install sdl2 sdl2_image` on macOS).

## Project Overview

Road intersection simulation with SDL2 graphics. Vehicles spawn from four cardinal directions and navigate through an intersection with collision avoidance.

## Architecture

### Core Loop
[main.rs](src/main.rs) - SDL2 initialization, 60 FPS game loop, event handling

### Key Components

**Renderer** ([render/mod.rs](src/render/mod.rs))
- Central coordinator owning canvas, vehicles HashMap, car textures, statistics, and IntersectionManager
- `draw_vehicles()` orchestrates the simulation: calculates speed factors, moves vehicles, tracks close calls
- Anti-spam check via `is_spawn_free()` prevents overlapping spawns

**IntersectionManager** ([intersection.rs](src/intersection.rs))
- Trajectory prediction system: `predict_trajectory()` simulates future positions for 10 frames
- `get_speed_factor()` returns 0.0-1.0 based on predicted collision timing (0-2 frames → stop, 3-5 → 0.3, 6-8 → 0.6)
- Zone reservation system (6x6 grid) for intersection occupancy tracking

**Vehicle** ([simulation/vehicles.rs](src/simulation/vehicles.rs))
- State: id, origin, direction, velocity (100-300), vector, orientation, rect, distance_traveled
- `r#move()` applies speed_factor, checks safety distance, handles turning, returns (exited, close_call)
- `turn()` triggers at DISTANCE_LEFT (9.5 tiles) or DISTANCE_RIGHT (6.5 tiles) from spawn
- Collision detection via rectangle intersection with safety margin

**Statistics** ([statistics.rs](src/statistics.rs))
- Tracks: vehicles_passed, max simultaneous, velocity range, crossing times, close_calls
- Displayed on program exit

### Control Flow
1. Input spawns vehicle → `Renderer::insert_vehicle()` with anti-spam check
2. Each frame: `Renderer::draw_vehicles()` iterates all vehicles
3. Per vehicle: `IntersectionManager::get_speed_factor()` predicts collisions
4. Vehicle moves with speed_factor, checks safety distance, handles turning
5. Exited vehicles update statistics and release zones

### Input
- Arrow keys spawn vehicles from corresponding origin (e.g., Down → NORTH origin going south)
- R spawns random vehicle (random origin + direction)
- ESC/Quit exits and shows statistics
