use std::collections::{HashMap, VecDeque};
use crate::config::*;
use crate::simulation::vehicles::{Direction, Origin, Vehicle};
use sdl2::rect::Rect;

/// Zone du carrefour - divisé en grille pour éviter les collisions
#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
pub struct Zone {
    pub row: u32,
    pub col: u32,
}

/// Gestionnaire intelligent du carrefour
pub struct IntersectionManager {
    /// Zones actuellement réservées par des véhicules (vehicle_id -> zones)
    reserved_zones: HashMap<u32, Vec<Zone>>,
    /// File d'attente par origine et direction
    waiting_queues: HashMap<(Origin, Direction), VecDeque<u32>>,
    /// Temps d'attente par véhicule
    waiting_times: HashMap<u32, f32>,
}

impl IntersectionManager {
    pub fn new() -> Self {
        Self {
            reserved_zones: HashMap::new(),
            waiting_queues: HashMap::new(),
            waiting_times: HashMap::new(),
        }
    }

    /// Calcule les zones occupées par un rectangle
    fn get_zones_for_rect(rect: &Rect) -> Vec<Zone> {
        let mut zones = Vec::new();

        // Zone du carrefour: de (GRID_WIDTH/2 - 3*CASE_SIZE) à (GRID_WIDTH/2 + 3*CASE_SIZE)
        let intersection_start = (GRID_WIDTH_PIXELS / 2 - 3 * CASE_SIZE) as i32;
        let intersection_end = (GRID_WIDTH_PIXELS / 2 + 3 * CASE_SIZE) as i32;

        // Si le véhicule n'est pas dans la zone du carrefour, pas de zones
        if rect.x + rect.w < intersection_start || rect.x > intersection_end ||
           rect.y + rect.h < intersection_start || rect.y > intersection_end {
            return zones;
        }

        // Calculer les zones occupées (grille 6x6 dans le carrefour)
        for x in (rect.x.max(intersection_start)..=(rect.x + rect.w).min(intersection_end)).step_by(CASE_SIZE as usize) {
            for y in (rect.y.max(intersection_start)..=(rect.y + rect.h).min(intersection_end)).step_by(CASE_SIZE as usize) {
                let col = ((x - intersection_start) / CASE_SIZE as i32) as u32;
                let row = ((y - intersection_start) / CASE_SIZE as i32) as u32;
                if col < 6 && row < 6 {
                    zones.push(Zone { row, col });
                }
            }
        }

        zones
    }

    /// Prédit la trajectoire future d'un véhicule
    pub fn predict_trajectory(&self, vehicle: &Vehicle, steps: u32) -> Vec<Rect> {
        let mut trajectory = Vec::new();
        let mut current_rect = vehicle.rect;
        let mut current_vector = vehicle.vector;
        let mut current_direction = vehicle.direction.clone();
        let mut current_orientation = vehicle.orientation.clone();

        let step_distance = vehicle.velocity as f32 / 60.0;

        for _ in 0..steps {
            // Calculer la distance depuis le spawn
            let distance_from_start: f32 = match current_orientation {
                crate::simulation::vehicles::Orientation::RIGHT => {
                    (current_rect.x as f32 - WEST_SPAWN.0).abs()
                },
                crate::simulation::vehicles::Orientation::LEFT => {
                    (current_rect.x as f32 - EAST_SPAWN.0).abs()
                },
                crate::simulation::vehicles::Orientation::UP => {
                    (current_rect.y as f32 - SOUTH_SPAWN.1).abs()
                },
                crate::simulation::vehicles::Orientation::DOWN => {
                    (current_rect.y as f32 - NORTH_SPAWN.1).abs()
                }
            };

            // Simuler le virage
            match current_direction {
                Direction::TURN_LEFT => {
                    if distance_from_start >= DISTANCE_LEFT {
                        current_orientation = match current_orientation {
                            crate::simulation::vehicles::Orientation::RIGHT => crate::simulation::vehicles::Orientation::UP,
                            crate::simulation::vehicles::Orientation::LEFT => crate::simulation::vehicles::Orientation::DOWN,
                            crate::simulation::vehicles::Orientation::UP => crate::simulation::vehicles::Orientation::LEFT,
                            crate::simulation::vehicles::Orientation::DOWN => crate::simulation::vehicles::Orientation::RIGHT,
                        };
                        current_direction = Direction::AHEAD;
                        current_vector = (current_vector.1, -current_vector.0);
                        (current_rect.w, current_rect.h) = (current_rect.h, current_rect.w);
                    }
                },
                Direction::TURN_RIGHT => {
                    if distance_from_start >= DISTANCE_RIGHT {
                        current_orientation = match current_orientation {
                            crate::simulation::vehicles::Orientation::RIGHT => crate::simulation::vehicles::Orientation::DOWN,
                            crate::simulation::vehicles::Orientation::LEFT => crate::simulation::vehicles::Orientation::UP,
                            crate::simulation::vehicles::Orientation::UP => crate::simulation::vehicles::Orientation::RIGHT,
                            crate::simulation::vehicles::Orientation::DOWN => crate::simulation::vehicles::Orientation::LEFT,
                        };
                        current_direction = Direction::AHEAD;
                        current_vector = (-current_vector.1, current_vector.0);
                        (current_rect.w, current_rect.h) = (current_rect.h, current_rect.w);
                    }
                },
                Direction::AHEAD => {}
            }

            // Avancer
            current_rect.x += (current_vector.0 * step_distance) as i32;
            current_rect.y += (current_vector.1 * step_distance) as i32;

            trajectory.push(current_rect);
        }

        trajectory
    }

    /// Calcule le facteur de vitesse (0.0 à 1.0) basé sur la proximité des autres véhicules
    /// Retourne 1.0 = vitesse normale, 0.0 = arrêt complet
    pub fn get_speed_factor(&self, vehicle: &Vehicle, vehicles: &HashMap<u32, Vehicle>) -> f32 {
        // Prédire seulement 10 frames (environ 0.17 secondes)
        let prediction_frames = 10;
        let my_trajectory = self.predict_trajectory(vehicle, prediction_frames);

        let mut min_collision_frame = prediction_frames as i32;

        for other_vehicle in vehicles.values() {
            if other_vehicle.id == vehicle.id {
                continue;
            }

            let other_trajectory = self.predict_trajectory(other_vehicle, prediction_frames);

            // Trouver la première frame de collision potentielle
            for (i, my_rect) in my_trajectory.iter().enumerate() {
                if i < other_trajectory.len() {
                    if Self::rects_intersect(my_rect, &other_trajectory[i]) {
                        min_collision_frame = min_collision_frame.min(i as i32);
                        break;
                    }
                }
            }
        }

        // Calculer le facteur de vitesse basé sur la distance temporelle jusqu'à la collision
        // Note: Les véhicules ne s'arrêtent JAMAIS complètement, ils ralentissent seulement
        if min_collision_frame <= 2 {
            // Collision imminente (< 3 frames) : vitesse minimale (33%)
            0.33
        } else if min_collision_frame <= 5 {
            // Collision proche (3-5 frames) : ralentir fortement (50%)
            0.5
        } else if min_collision_frame <= 8 {
            // Collision prochaine (6-8 frames) : ralentir modérément (75%)
            0.75
        } else {
            // Pas de collision imminente : vitesse normale
            1.0
        }
    }

    /// Vérifie si un véhicule peut passer (compatibilité)
    pub fn can_proceed(&self, vehicle: &Vehicle, vehicles: &HashMap<u32, Vehicle>) -> bool {
        self.get_speed_factor(vehicle, vehicles) > 0.0
    }

    /// Vérifie si deux rectangles se croisent
    fn rects_intersect(r1: &Rect, r2: &Rect) -> bool {
        !(r1.x > r2.x + r2.w || r1.x + r1.w < r2.x ||
          r1.y > r2.y + r2.h || r1.y + r1.h < r2.y)
    }

    /// Réserve les zones pour un véhicule
    pub fn reserve_zones(&mut self, vehicle_id: u32, rect: &Rect) {
        let zones = Self::get_zones_for_rect(rect);
        self.reserved_zones.insert(vehicle_id, zones);
    }

    /// Libère les zones d'un véhicule
    pub fn release_zones(&mut self, vehicle_id: u32) {
        self.reserved_zones.remove(&vehicle_id);
        self.waiting_times.remove(&vehicle_id);
    }

    /// Met à jour le temps d'attente d'un véhicule
    pub fn update_waiting_time(&mut self, vehicle_id: u32, delta: f32) {
        *self.waiting_times.entry(vehicle_id).or_insert(0.0) += delta;
    }

    /// Obtient le temps d'attente d'un véhicule
    pub fn get_waiting_time(&self, vehicle_id: u32) -> f32 {
        *self.waiting_times.get(&vehicle_id).unwrap_or(&0.0)
    }

    /// Calcule la priorité d'un véhicule (plus haut = plus prioritaire)
    pub fn get_priority(&self, vehicle: &Vehicle) -> f32 {
        let waiting_time = self.get_waiting_time(vehicle.id);

        // Priorité basée sur:
        // - Temps d'attente (plus on attend, plus on est prioritaire)
        // - Les virages à droite ont une légère priorité (moins d'interférence)
        let direction_bonus = match vehicle.direction {
            Direction::TURN_RIGHT => 0.5,
            Direction::AHEAD => 0.0,
            Direction::TURN_LEFT => -0.5,
        };

        waiting_time + direction_bonus
    }
}
