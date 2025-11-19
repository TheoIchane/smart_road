use std::time::Instant;

#[derive(Debug)]
pub struct Statistics {
    pub vehicles_passed: u32,
    pub max_vehicles_at_once: u32,
    pub current_vehicles: u32,
    pub max_velocity: u16,
    pub min_velocity: u16,
    pub max_crossing_time: f32,
    pub min_crossing_time: f32,
    pub close_calls: u32,
    pub start_time: Instant,
}

impl Statistics {
    pub fn new() -> Self {
        Self {
            vehicles_passed: 0,
            max_vehicles_at_once: 0,
            current_vehicles: 0,
            max_velocity: 0,
            min_velocity: u16::MAX,
            max_crossing_time: 0.0,
            min_crossing_time: f32::MAX,
            close_calls: 0,
            start_time: Instant::now(),
        }
    }

    pub fn vehicle_spawned(&mut self, velocity: u16) {
        self.current_vehicles += 1;
        if self.current_vehicles > self.max_vehicles_at_once {
            self.max_vehicles_at_once = self.current_vehicles;
        }

        if velocity > self.max_velocity {
            self.max_velocity = velocity;
        }
        if velocity < self.min_velocity {
            self.min_velocity = velocity;
        }
    }

    pub fn vehicle_passed(&mut self, crossing_time: f32) {
        self.vehicles_passed += 1;
        self.current_vehicles = self.current_vehicles.saturating_sub(1);

        if crossing_time > self.max_crossing_time {
            self.max_crossing_time = crossing_time;
        }
        if crossing_time < self.min_crossing_time {
            self.min_crossing_time = crossing_time;
        }
    }

    pub fn record_close_call(&mut self) {
        self.close_calls += 1;
    }

    pub fn display(&self) {
        let total_time = self.start_time.elapsed().as_secs_f32();

        println!("\n╔══════════════════════════════════════╗");
        println!("║       STATISTIQUES DE SIMULATION      ║");
        println!("╠══════════════════════════════════════╣");
        println!("║ Durée totale: {:>18.1}s ║", total_time);
        println!("╠══════════════════════════════════════╣");
        println!("║ Véhicules passés: {:>17} ║", self.vehicles_passed);
        println!("║ Max véhicules simultanés: {:>9} ║", self.max_vehicles_at_once);
        println!("╠══════════════════════════════════════╣");

        if self.max_velocity > 0 {
            println!("║ Vitesse max: {:>20} ║", self.max_velocity);
            println!("║ Vitesse min: {:>20} ║",
                if self.min_velocity == u16::MAX { 0 } else { self.min_velocity });
        } else {
            println!("║ Vitesse max: {:>20} ║", "N/A");
            println!("║ Vitesse min: {:>20} ║", "N/A");
        }

        println!("╠══════════════════════════════════════╣");

        if self.max_crossing_time > 0.0 {
            println!("║ Temps max traversée: {:>12.2}s ║", self.max_crossing_time);
            println!("║ Temps min traversée: {:>12.2}s ║",
                if self.min_crossing_time == f32::MAX { 0.0 } else { self.min_crossing_time });
        } else {
            println!("║ Temps max traversée: {:>13} ║", "N/A");
            println!("║ Temps min traversée: {:>13} ║", "N/A");
        }

        println!("╠══════════════════════════════════════╣");
        println!("║ Close calls: {:>20} ║", self.close_calls);
        println!("╚══════════════════════════════════════╝\n");
    }
}
