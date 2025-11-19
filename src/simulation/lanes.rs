use std::collections::{HashMap, VecDeque};
use crate::simulation::vehicles::Vehicle;

pub fn create_lanes() -> HashMap<String,HashMap<String,VecDeque<Vehicle>>> {
    let origins : [&str;4]  = ["North","South","East","West"];
    let directions : [&str;3] = ["Left","Right","Ahead"];
    let mut lanes: HashMap<String,HashMap<String,VecDeque<Vehicle>>> = HashMap::new();
    for o in origins {
        let mut dir_map : HashMap<String,VecDeque<Vehicle>> = HashMap::new();
        for d in directions {
            dir_map.insert(d.to_string(),VecDeque::new());
        }
        lanes.insert(o.to_string(),dir_map);
    }
    lanes
}