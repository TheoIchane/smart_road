use std::collections::{HashMap, VecDeque};
use crate::config::*;
use crate::simulation::vehicles::{Direction, Origin, Vehicle};
use sdl2::rect::Rect;

/// Position relative d'un véhicule par rapport à un autre
#[derive(Debug, Clone, Copy, PartialEq)]
pub enum RelativePosition {
    Right,   // Vient de ma droite
    Left,    // Vient de ma gauche
    Front,   // Vient d'en face
    Same,    // Même origine
}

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
    /// Véhicules engagés dans le carrefour (ne peuvent plus s'arrêter)
    engaged_vehicles: HashMap<u32, bool>,
    /// TURN_LEFT actuellement dans le carrefour par origine (1 max par origine)
    turn_left_in_intersection: HashMap<Origin, u32>,
}

/// Limites du carrefour 4x4 (zone engagée)
const ZONE_4X4_START: i32 = (GRID_WIDTH_PIXELS / 2 - 2 * CASE_SIZE) as i32;
const ZONE_4X4_END: i32 = (GRID_WIDTH_PIXELS / 2 + 2 * CASE_SIZE) as i32;

/// Limites du carrefour 6x6 (zone de décision)
const ZONE_6X6_START: i32 = (GRID_WIDTH_PIXELS / 2 - 3 * CASE_SIZE) as i32;
const ZONE_6X6_END: i32 = (GRID_WIDTH_PIXELS / 2 + 3 * CASE_SIZE) as i32;

impl IntersectionManager {
    pub fn new() -> Self {
        Self {
            reserved_zones: HashMap::new(),
            waiting_queues: HashMap::new(),
            waiting_times: HashMap::new(),
            engaged_vehicles: HashMap::new(),
            turn_left_in_intersection: HashMap::new(),
        }
    }

    /// Vérifie si un véhicule est dans la zone 4x4 (engagé)
    pub fn is_in_4x4(rect: &Rect) -> bool {
        let center_x = rect.x + rect.w / 2;
        let center_y = rect.y + rect.h / 2;
        center_x >= ZONE_4X4_START && center_x <= ZONE_4X4_END &&
        center_y >= ZONE_4X4_START && center_y <= ZONE_4X4_END
    }

    /// Vérifie si un véhicule est dans la zone 6x6 (décision)
    pub fn is_in_6x6(rect: &Rect) -> bool {
        let center_x = rect.x + rect.w / 2;
        let center_y = rect.y + rect.h / 2;
        center_x >= ZONE_6X6_START && center_x <= ZONE_6X6_END &&
        center_y >= ZONE_6X6_START && center_y <= ZONE_6X6_END
    }

    /// Alias pour compatibilité
    pub fn is_in_intersection(rect: &Rect) -> bool {
        Self::is_in_4x4(rect)
    }

    /// Vérifie si un véhicule est engagé (a franchi la ligne d'engagement)
    pub fn is_engaged(&self, vehicle_id: u32) -> bool {
        *self.engaged_vehicles.get(&vehicle_id).unwrap_or(&false)
    }

    /// Marque un véhicule comme engagé
    pub fn set_engaged(&mut self, vehicle_id: u32) {
        self.engaged_vehicles.insert(vehicle_id, true);
    }

    /// Vérifie si une voiture TURN_LEFT peut entrer (1 par origine max)
    pub fn can_turn_left_enter(&self, origin: &Origin) -> bool {
        !self.turn_left_in_intersection.contains_key(origin)
    }

    /// Enregistre une voiture TURN_LEFT dans le carrefour
    pub fn register_turn_left(&mut self, origin: Origin, vehicle_id: u32) {
        self.turn_left_in_intersection.insert(origin, vehicle_id);
    }

    /// Libère la place TURN_LEFT pour une origine
    pub fn release_turn_left(&mut self, vehicle_id: u32) {
        self.turn_left_in_intersection.retain(|_, &mut id| id != vehicle_id);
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

    /// Calcule le facteur de vitesse (0.0 à 1.0) basé sur les zones
    ///
    /// Zones:
    /// - Externe: vitesse MAX
    /// - 6x6: décision (stop si non-prioritaire, sinon continue)
    /// - 4x4: engagé (prioritaire = MAX, non-prioritaire = adapte)
    pub fn get_speed_factor(&self, vehicle: &Vehicle, vehicles: &HashMap<u32, Vehicle>) -> f32 {
        // TURN_RIGHT: toujours vitesse MAX, hors système
        if matches!(vehicle.direction, Direction::TURN_RIGHT) {
            return 1.0;
        }

        let in_6x6 = Self::is_in_6x6(&vehicle.rect);
        let in_4x4 = Self::is_in_4x4(&vehicle.rect);

        // Zone externe: vitesse MAX
        if !in_6x6 {
            return 1.0;
        }

        // TURN_LEFT: vérifier si la place est disponible
        if matches!(vehicle.direction, Direction::TURN_LEFT) {
            if !self.can_turn_left_enter(&vehicle.origin) {
                if let Some(&registered_id) = self.turn_left_in_intersection.get(&vehicle.origin) {
                    if registered_id != vehicle.id {
                        return 0.0; // Attendre son tour
                    }
                }
            }
        }

        // Chercher les conflits avec les autres véhicules
        let mut min_collision_frame = 15_i32;

        for other_vehicle in vehicles.values() {
            if other_vehicle.id == vehicle.id {
                continue;
            }

            // Ignorer les TURN_RIGHT
            if matches!(other_vehicle.direction, Direction::TURN_RIGHT) {
                continue;
            }

            // Ignorer les véhicules de même origine
            if vehicle.origin == other_vehicle.origin {
                continue;
            }

            // Vérifier si je dois céder à cet autre véhicule
            if self.must_yield_to(vehicle, other_vehicle) {
                // Prédire collision
                let my_trajectory = self.predict_trajectory(vehicle, 10);
                let other_trajectory = self.predict_trajectory(other_vehicle, 10);

                for (i, my_rect) in my_trajectory.iter().enumerate() {
                    if i < other_trajectory.len() {
                        if Self::rects_intersect(my_rect, &other_trajectory[i]) {
                            min_collision_frame = min_collision_frame.min(i as i32);
                            break;
                        }
                    }
                }
            }
        }

        // Si aucune collision proche (> 8 frames), vitesse MAX
        if min_collision_frame > 8 {
            return 1.0;
        }

        // Zone 6x6 (pas encore engagé dans 4x4): stop si non-prioritaire
        if in_6x6 && !in_4x4 {
            return 0.0;
        }

        // Zone 4x4 (engagé): adapter la vitesse selon la collision
        if min_collision_frame <= 2 {
            0.0
        } else if min_collision_frame <= 5 {
            0.3
        } else if min_collision_frame <= 8 {
            0.6
        } else {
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
        self.engaged_vehicles.remove(&vehicle_id);
        self.release_turn_left(vehicle_id);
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

    /// Détermine la position relative d'un autre véhicule par rapport à moi
    /// Basé sur les origins dans un carrefour (sens horaire: NORTH -> EAST -> SOUTH -> WEST)
    pub fn get_relative_position(my_origin: &Origin, other_origin: &Origin) -> RelativePosition {
        match (my_origin, other_origin) {
            // Même origine
            (Origin::NORTH, Origin::NORTH) |
            (Origin::SOUTH, Origin::SOUTH) |
            (Origin::EAST, Origin::EAST) |
            (Origin::WEST, Origin::WEST) => RelativePosition::Same,

            // En face
            (Origin::NORTH, Origin::SOUTH) |
            (Origin::SOUTH, Origin::NORTH) |
            (Origin::EAST, Origin::WEST) |
            (Origin::WEST, Origin::EAST) => RelativePosition::Front,

            // À ma droite (sens horaire)
            (Origin::NORTH, Origin::WEST) |
            (Origin::WEST, Origin::SOUTH) |
            (Origin::SOUTH, Origin::EAST) |
            (Origin::EAST, Origin::NORTH) => RelativePosition::Right,

            // À ma gauche
            (Origin::NORTH, Origin::EAST) |
            (Origin::EAST, Origin::SOUTH) |
            (Origin::SOUTH, Origin::WEST) |
            (Origin::WEST, Origin::NORTH) => RelativePosition::Left,
        }
    }

    /// Vérifie si deux véhicules ont des trajectoires conflictuelles
    /// Basé sur l'arborescence des conflits établie
    pub fn has_conflict(my_direction: &Direction, my_origin: &Origin,
                        other_direction: &Direction, other_origin: &Origin) -> bool {
        let relative_pos = Self::get_relative_position(my_origin, other_origin);

        // TURN_RIGHT n'a jamais de conflit
        if matches!(my_direction, Direction::TURN_RIGHT) {
            return false;
        }

        // Même origine = pas de conflit (ils sont sur des voies parallèles)
        if relative_pos == RelativePosition::Same {
            return false;
        }

        match my_direction {
            Direction::TURN_RIGHT => false, // Déjà géré ci-dessus

            Direction::AHEAD => {
                // 3 conflits possibles
                match relative_pos {
                    RelativePosition::Left => {
                        // Conflit avec AHEAD et TURN_LEFT venant de gauche
                        matches!(other_direction, Direction::AHEAD | Direction::TURN_LEFT)
                    },
                    RelativePosition::Front => {
                        // Conflit avec TURN_LEFT venant d'en face
                        matches!(other_direction, Direction::TURN_LEFT)
                    },
                    _ => false,
                }
            },

            Direction::TURN_LEFT => {
                // 6 conflits possibles
                match relative_pos {
                    RelativePosition::Left => {
                        // Conflit avec AHEAD et TURN_LEFT venant de gauche
                        matches!(other_direction, Direction::AHEAD | Direction::TURN_LEFT)
                    },
                    RelativePosition::Front => {
                        // Conflit avec AHEAD et TURN_LEFT venant d'en face
                        matches!(other_direction, Direction::AHEAD | Direction::TURN_LEFT)
                    },
                    RelativePosition::Right => {
                        // Conflit avec AHEAD et TURN_LEFT venant de droite
                        matches!(other_direction, Direction::AHEAD | Direction::TURN_LEFT)
                    },
                    _ => false,
                }
            },
        }
    }

    /// Détermine si je dois céder le passage à un autre véhicule
    /// Règle: priorité à droite + gestion des deadlocks par ancienneté
    pub fn must_yield_to(&self, me: &Vehicle, other: &Vehicle) -> bool {
        // Pas de conflit = pas besoin de céder
        if !Self::has_conflict(&me.direction, &me.origin, &other.direction, &other.origin) {
            return false;
        }

        let relative_pos = Self::get_relative_position(&me.origin, &other.origin);

        // Règle de priorité à droite
        if relative_pos == RelativePosition::Right {
            // L'autre vient de ma droite = je cède
            return true;
        }

        // Cas spécial: face à face avec conflits (ex: les deux tournent à gauche)
        if relative_pos == RelativePosition::Front {
            // Départager par ancienneté (le plus vieux passe en premier)
            if me.spawn_time > other.spawn_time {
                return true;
            }
        }

        // Cas de deadlock potentiel: vérifier l'ancienneté
        // Si l'autre attend depuis plus longtemps et a une priorité plus haute
        let my_priority = self.get_priority(me);
        let other_priority = self.get_priority(other);

        // Si l'autre a une priorité nettement supérieure (attend depuis longtemps)
        if other_priority > my_priority + 2.0 {
            return true;
        }

        false
    }
}
