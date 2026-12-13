use std::{
    collections::{HashMap, HashSet},
    fs::read_to_string,
};

fn main() {
    let part = std::env::args().nth(1).unwrap().parse::<i32>().unwrap();

    let manual = read_to_string("06/input.txt").expect("File read error");

    let mut light_grid: HashMap<&str, HashSet<&str>> = HashMap::new();

    for line in manual.lines() {
        let (light, connections) = line.split_once("-").expect("no way");

        for connected_light in connections.split(",") {
            light_grid.entry(light).or_default().insert(connected_light);
            light_grid.entry(connected_light).or_default().insert(light);
        }
    }

    if part == 1 {
        let mut outside_lights: HashSet<&str> = HashSet::new();

        for (light, connections) in &light_grid {
            if connections.len() < 4 {
                outside_lights.insert(light);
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
    } else {
        let arbitrary_corner: &str = light_grid
            .iter()
            .find_map(|(l, n)| if n.len() == 2 { Some(*l) } else { None })
            .expect("there are 4 corners");

        let mut coords: HashMap<&str, (u32, u32)> = HashMap::new();

        coords.insert(arbitrary_corner, (0, 0));

        let mut current_node: &str = arbitrary_corner;
        let mut column_idx: u32 = 1;

        while let Some(right_neighbor) = light_grid
            .get(current_node)
            .expect("no neighbors??")
            .iter()
            .find_map(|n| {
                if light_grid.get(n).expect("no neighbors??").len() < 4 && !coords.contains_key(n) {
                    Some(*n)
                } else {
                    None
                }
            })
        {
            coords.insert(right_neighbor, (0, column_idx));
            column_idx += 1;

            if light_grid
                .get(right_neighbor)
                .expect("no neighbors??")
                .len()
                == 2
            {
                break;
            }
            current_node = right_neighbor;
        }

        let mut current_row: HashSet<&str> = HashSet::from(coords.keys().copied().collect::<HashSet<_>>());
        let mut row_higher: HashSet<&str> = HashSet::new();

        for _ in 0..(current_row.len() - 1) {
            for node in &current_row {
                row_higher.extend(light_grid.get(node).expect("no neighbors??"));
            }

            row_higher.retain(|n| !coords.contains_key(n));

        }


        println!("{coords:?}");
    }
}
