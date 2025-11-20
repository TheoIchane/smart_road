# Agent Briefing: Smart Road Intersection Project

## Project Context

You are taking over a **Rust SDL2 road intersection simulation** project. This is an autonomous vehicle (AV) traffic management system with **no traffic lights** - vehicles must navigate a cross intersection using a smart collision avoidance algorithm.

## Project Requirements (from smart_road_consigne.md)

### Core Functionality
1. **Cross intersection** with 4 cardinal directions (North, South, East, West)
2. **3 route types per origin**: TURN_RIGHT, AHEAD, TURN_LEFT
3. **No traffic lights** - pure algorithm-based collision avoidance
4. **Autonomous vehicles (AVs)** with physics: velocity = distance / time
5. **Safety distance** - vehicles must never collide, maintain safe spacing
6. **3+ velocity levels** - vehicles adjust speed to avoid collisions

### Input Controls
- **Arrow Keys**: Spawn vehicles from corresponding direction
  - Up → vehicle from South going North
  - Down → vehicle from North going South
  - Right → vehicle from West going East
  - Left → vehicle from East going West
- **R key**: Continuous random vehicle generation
- **ESC**: Exit and show statistics window

### Statistics (displayed on exit)
- Max vehicles that passed intersection
- Max/Min velocity achieved
- Max/Min crossing time (from detection to exit)
- Close calls (safety distance violations)

### Validation Criteria (from smart_road_audit.md)
✅ Vehicles spawn from correct cardinal directions
✅ Arrow keys spawn vehicles with **random routes** (not just AHEAD)
✅ R key spawns **continuous stream** of random vehicles
✅ **Zero collisions** in all scenarios (same lane, conflicting routes, stress tests)
✅ Vehicles reduce velocity when collision risk detected
✅ Anti-spam system prevents vehicles spawning on top of each other
✅ Low traffic congestion (<8 vehicles stuck per lane)
✅ Statistics displayed in **window** (not console) on ESC
✅ Correct time measurement (from intersection detection to exit)

---

## Current Implementation State

### Architecture Overview

**Main Loop** ([main.rs](src/main.rs))
- SDL2 60 FPS game loop
- Keyboard event handling
- Calls `Renderer::draw_vehicles()` each frame

**Renderer** ([render/mod.rs](src/render/mod.rs))
- Owns: vehicles HashMap, IntersectionManager, Statistics, textures
- `draw_vehicles()`: Main coordination function
  - Calculates speed_factor for each vehicle
  - Moves vehicles
  - Tracks engagement (4x4 zone entry)
  - Updates statistics
- `is_spawn_free()`: Anti-spam check

**IntersectionManager** ([intersection.rs](src/intersection.rs))
- **Zone system**: 6x6 decision zone, 4x4 engagement zone
- `get_speed_factor(vehicle, all_vehicles) -> f32`: Core collision avoidance
  - Returns 0.0-1.0 speed multiplier
  - TURN_RIGHT always returns 1.0 (no rules apply)
  - Checks priority rules (priorité à droite)
  - Predicts trajectories to detect collisions
- `predict_trajectory()`: Simulates 10 frames ahead
- `must_yield_to()`: Priority logic (right-of-way + seniority)
- `has_conflict()`: Conflict tree (TURN_RIGHT: 0, AHEAD: 3, TURN_LEFT: 6)
- Zone tracking: TURN_LEFT limit (1 per origin in intersection)

**Vehicle** ([simulation/vehicles.rs](src/simulation/vehicles.rs))
- State: id, origin, direction, velocity (100-300), vector, rect, spawn_time, engaged
- `r#move(speed_factor, vehicles)`: Movement logic
  - Calls safety net with speed_factor
  - Handles turning at DISTANCE_LEFT/RIGHT
  - Returns (exited, close_call)
- `check_safety_distance_with_factor()`: **Safety net**
  - Emergency brake if collision imminent
  - Checks SAFETY_DISTANCE * 0.5 ahead
  - Returns (new_x, new_y, close_call)

**Statistics** ([statistics.rs](src/statistics.rs))
- Tracks all required metrics
- Displayed on program exit

---

## Priority System Implementation

### Rules Applied
1. **TURN_RIGHT**: Always max speed, exempt from all rules
2. **Priorité à droite** (right-of-way): Vehicles yield to traffic from their right
3. **Seniority**: In deadlock situations, older vehicles (lower spawn_time) have priority
4. **Zone-based**: External→MAX, 6x6→stop if must yield, 4x4→adapt speed

### Conflict Tree (from has_conflict function)
- **TURN_RIGHT**: 0 conflicts (always safe)
- **AHEAD**: 3 conflicts (Left-AHEAD, Left-TURN_LEFT, Front-TURN_LEFT)
- **TURN_LEFT**: 6 conflicts (crosses all other directions)

### get_speed_factor() Logic Flow
```
1. TURN_RIGHT → return 1.0 immediately
2. Not in 6x6 zone → return 1.0 (external zone)
3. TURN_LEFT waiting for slot → return 0.0
4. For each other vehicle:
   - Skip same origin, TURN_RIGHT
   - If must_yield_to(other):
     - Predict collision in next 10 frames
     - Track min_collision_frame
5. If collision >8 frames away → return 1.0
6. In 6x6 but not 4x4 → return 0.0 (must stop before entering)
7. In 4x4 (engaged) → return speed based on collision distance:
   - ≤2 frames: 0.0
   - ≤5 frames: 0.3
   - ≤8 frames: 0.6
   - >8 frames: 1.0
```

---

## Current Issues & Challenges

### ❌ Known Problems (from conversation history)

1. **Collisions still occur** despite safety measures
2. **Vehicles too slow**: Don't reach max speed when they should
3. **Over-cautious behavior**: Vehicles slow down preemptively even when path is clear

### Recent Changes (Last Session)
- Optimized `get_speed_factor()`: Reduced prediction from 15→10 frames, only slows if collision ≤8 frames
- Safety net returned to original (blocks everyone equally)
- Removed `dominated` flag - now checks collision distance directly

### Failed Approaches (Don't Repeat)
❌ Adding priority rules to safety net → causes collisions
❌ Exempting TURN_RIGHT from safety net → causes collisions
❌ Making priority vehicles ignore safety net → causes collisions
❌ Reducing safety net to 50% speed for priority → still too slow

---

## Root Cause Hypothesis

The fundamental tension:
- **`get_speed_factor()`** correctly identifies priority and returns 1.0 for safe vehicles
- **Safety net** overrides this with emergency brake when vehicles get close
- **Problem**: Vehicles that should yield don't stop **early enough** in `get_speed_factor()`, so they trigger the safety net of priority vehicles

The safety net is a **last-resort backup** that should rarely activate. When it activates frequently, it means `get_speed_factor()` isn't working correctly.

---

## Your Mission

### Primary Objective
**Fix collision avoidance so that:**
1. ✅ **Zero collisions** in all test scenarios
2. ✅ **TURN_RIGHT always at max speed** (currently blocked by safety net)
3. ✅ **Priority vehicles not slowed down** by vehicles that should yield
4. ✅ **Vehicles accelerate normally**, only slow when necessary

### Key Constraints
- **DO NOT** modify safety net to ignore vehicles (causes collisions)
- **DO** ensure vehicles that must yield stop **before** triggering safety nets
- **KEEP** the zone system (6x6 decision, 4x4 engagement)
- **PRESERVE** the priority rules (priorité à droite, TURN_RIGHT exempt)

### Suggested Investigation Areas

1. **`must_yield_to()` accuracy** - Is it correctly identifying who should yield?
2. **Trajectory prediction** - Is `predict_trajectory()` accurate after turns?
3. **Zone boundaries** - Are vehicles stopping at the right distance from 4x4 zone?
4. **Same origin handling** - Line 242-244 skips same origin vehicles, but they can still collide on same lane
5. **Speed factor timing** - Does 10-frame prediction give enough reaction time?

### Testing Strategy
1. **Arrow key spawns** must generate **random routes** (verify this works)
2. **R key** must spawn **continuous** vehicles (verify this works)
3. **Same lane test**: 3 vehicles same origin → no collision
4. **Conflict test**: 4 vehicles conflicting routes → no collision
5. **TURN_RIGHT test**: Verify always at max speed
6. **Stress test**: R key for 1 minute → zero collisions, low congestion

---

## Code Navigation Quick Reference

### Critical Functions
- [get_speed_factor()](src/intersection.rs#L203) - Core collision avoidance logic
- [must_yield_to()](src/intersection.rs#L425) - Priority determination
- [check_safety_distance_with_factor()](src/simulation/vehicles.rs#L157) - Safety net
- [predict_trajectory()](src/intersection.rs#L130) - Collision prediction
- [draw_vehicles()](src/render/mod.rs) - Main coordination loop

### Key Constants
```rust
SAFETY_DISTANCE = 60.0
ZONE_6X6_START/END = (GRID_WIDTH/2 ± 3*CASE_SIZE)
ZONE_4X4_START/END = (GRID_WIDTH/2 ± 2*CASE_SIZE)
DISTANCE_LEFT = 9.5 * CASE_SIZE (turn trigger)
DISTANCE_RIGHT = 6.5 * CASE_SIZE (turn trigger)
```

---

## Build & Run

```bash
# Requires SDL2 library
brew install sdl2 sdl2_image  # macOS

# Build
cargo build

# Run
cargo run

# Test
cargo test
```

**Controls**: Arrow keys (spawn), R (random continuous), ESC (exit + stats)

---

## Success Criteria

Your implementation is complete when:
- ✅ All audit tests pass (see smart_road_audit.md)
- ✅ Zero collisions in stress tests (R key for 1+ minute)
- ✅ TURN_RIGHT vehicles never slow down
- ✅ Priority vehicles flow smoothly
- ✅ Vehicles reach max speed when safe
- ✅ Traffic congestion stays low (<8 vehicles stuck)
- ✅ Statistics displayed correctly on exit

---

## Additional Context

### Design Decisions Made
- 6x6/4x4 zone system chosen over simple distance checks
- "Engaged" vehicles (in 4x4) can't stop completely (realistic behavior)
- TURN_LEFT limited to 1 per origin to prevent gridlock
- Safety net uses 0.5x safety distance for earlier detection

### Framework Patterns
- Rust ownership: Renderer owns vehicles, IntersectionManager is stateful
- SDL2: 60 FPS loop, manual rendering, texture management
- State management: HashMap<u32, Vehicle>, zone tracking, statistics accumulation

### Known Working Features
✅ SDL2 rendering and animation
✅ Vehicle spawning and removal
✅ Turning animation
✅ Statistics collection
✅ Anti-spam system
✅ Zone detection
✅ Priority calculation logic (may need tuning)

---

**Good luck! Focus on making `get_speed_factor()` more effective so the safety net becomes truly a last resort.**
