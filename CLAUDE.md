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
- [main.rs](src/main.rs) - SDL2 initialization, 60 FPS game loop, event handling

### Modules
- **config** - Grid dimensions (15x15 tiles, 50px each), spawn points, direction vectors, safety distances
- **render** - `Renderer` struct owns canvas, vehicles HashMap, and car textures. Draws intersection with dotted lane dividers
- **simulation/vehicles** - `Vehicle` struct with position, velocity, orientation. Handles movement, turning logic at distance thresholds, and rectangle-based collision detection
- **simulation/lanes** - Lane data structure (currently unused)
- **input** - Keyboard controls: Arrow keys spawn vehicles from corresponding direction, R spawns random vehicle

### Vehicle System
- Vehicles spawn off-screen based on Origin (NORTH/SOUTH/EAST/WEST)
- Direction (AHEAD/TURN_LEFT/TURN_RIGHT) determines lane and turn behavior
- Turning occurs at fixed distance thresholds (DISTANCE_LEFT, DISTANCE_RIGHT)
- Safety distance check prevents collisions using rectangle intersection

### Known Issue
Per recent commit: "vehicles follow their turns but still collisions" - collision detection needs work.
