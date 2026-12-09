use std::{
    collections::{HashMap, HashSet},
    fs::read_to_string,
};

fn main() {
    // let part = std::env::args().nth(1).unwrap().parse::<i32>().unwrap();

    let manual = read_to_string("06/input.txt").expect("File read error");

    let mut light_grid: HashMap<&str, HashSet<&str>> = HashMap::new();

    for line in manual.lines() {
        let (light, connections) = line.split_once("-").expect("no way");

        for connected_light in connections.split(",") {
            light_grid.entry(light).or_default().insert(connected_light);
            light_grid.entry(connected_light).or_default().insert(light);
        }
    }

    let mut outside_lights: HashSet<&str> = HashSet::new();
    let mut soon_to_be_outside_lights: HashSet<&str> = HashSet::new();

    for (light, connections) in &light_grid {
        if connections.len() < 4 {
            outside_lights.insert(light);
            for c in connections {
                soon_to_be_outside_lights.insert(c);
            }
        }
    }

    let mut unseen: HashSet<&str> =
        HashSet::from(light_grid.keys().copied().collect::<HashSet<_>>());

    loop {
        unseen.retain(|&v| !outside_lights.contains(v));

        if unseen.len() == 1 {
            break;
        }

        let mut outside_lights_neighbors: HashSet<&str> = HashSet::new();

        for light in &outside_lights {
            outside_lights_neighbors.extend(light_grid.get(light).expect("light not found?"));
        }

        outside_lights = outside_lights_neighbors
            .difference(&outside_lights)
            .copied()
            .collect();
    }

    println!("{}", unseen.iter().next().expect("surely"));
}
