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
        #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
        struct P {
            x: i64,
            y: i64,
        }

        impl P {
            fn sub(self, o: Self) -> Self {
                Self {
                    x: self.x - o.x,
                    y: self.y - o.y,
                }
            }
            fn add(self, o: Self) -> Self {
                Self {
                    x: self.x + o.x,
                    y: self.y + o.y,
                }
            }
            fn rot(self) -> Self {
                Self {
                    x: -self.y,
                    y: self.x,
                }
            }
        }

        fn apply(g: u32, flip: bool, p: P) -> P {
            let mut p = if flip { P { x: -p.x, y: p.y } } else { p };
            for _ in 0..g {
                p = p.rot();
            }
            p
        }

        let corner = *light_grid
            .iter()
            .find(|(_, n)| n.len() == 2)
            .expect("no corner found")
            .0;

        let mut column = vec![corner];

        loop {
            let last = *column.last().unwrap();

            let next = *light_grid[&last]
                .iter()
                .find(|&&n| !column.contains(&n) && light_grid[n].len() != 4)
                .expect("edge reached");
            column.push(next);

            let reached_corner = light_grid[&next].len() == 2;
            if reached_corner {
                break;
            }
        }

        let mut coords: HashMap<&str, P> = HashMap::new();

        for (row, light) in column.iter().enumerate() {
            coords.insert(
                *light,
                P {
                    x: 0,
                    y: row as i64,
                },
            );
        }

        let mut x = 1;

        loop {
            let mut next_column = Vec::with_capacity(column.len());

            for (row, light) in column.iter().enumerate() {
                let Some(next) = light_grid[light]
                    .iter()
                    .copied()
                    .find(|n| !coords.contains_key(n))
                else {
                    break;
                };

                coords.insert(
                    next,
                    P {
                        x: x,
                        y: row as i64,
                    },
                );
                next_column.push(next);
            }
            x += 1;

            if next_column.is_empty() {
                break;
            }
            column = next_column;
        }

        let anchor_labels = ["1", "2", "3"];
        // let anchor_coords = [P { x: 11, y: 20 }, P { x: 10, y: 22 }, P { x: 12, y: 20 }];
        // let target = "7"; // (12, 22)

        let anchor_coords = [P { x: 47, y: 30 }, P { x: 29, y: 59 }, P { x: 56, y: 35 }];
        let target = "2026";

        let mine_coords: Vec<P> = anchor_labels.iter().map(|n| coords[n]).collect();
        let a0 = mine_coords[0];

        'fit: for g in 0..4u32 {
            for flip in [true, false] {
                let t = |p: P| apply(g, flip, p.sub(a0)).add(anchor_coords[0]);

                if t(mine_coords[1]) == anchor_coords[1] && t(mine_coords[2]) == anchor_coords[2] {
                    println!("{:?}", t(coords[target]));
                    break 'fit;
                }
            }
        }
    }
}
