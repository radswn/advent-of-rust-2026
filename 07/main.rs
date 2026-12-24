use std::{collections::HashMap, fs::read_to_string};

fn main() {
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
    struct P {
        x: i64,
        y: i64,
    }

    let part = std::env::args().nth(1).unwrap().parse::<i32>().unwrap();

    let instructions = read_to_string("07/input.txt").expect("File read error");

    let mut known_coords: HashMap<&str, P> = HashMap::new();
    let mut betweens: HashMap<&str, (&str, &str)> = HashMap::new();
    let mut froms: HashMap<&str, HashMap<&str, P>> = HashMap::new();

    for line in instructions.lines() {
        let space_split: Vec<&str> = line.split(' ').collect();

        let target = space_split[0];
        let third_word = space_split[2];

        if third_word == "at" {
            let (x, y) = space_split[3].split_once(",").expect("sure");
            known_coords.insert(
                target,
                P {
                    x: x.parse().expect("is not int"),
                    y: y.parse().expect("is not int"),
                },
            );
        } else if third_word == "between" {
            betweens.insert(target, (space_split[3], space_split[5]));
        } else {
            // _ is x,y from _
            let (x, y) = space_split[2].split_once(',').expect("sure");

            froms.entry(target).or_default().insert(
                space_split[4],
                P {
                    x: x.parse().expect("not int"),
                    y: y.parse().expect("not int"),
                },
            );
        }
    }

    if part == 1 {
        while !known_coords.contains_key("SHOVEL") {
            for (target, neighbors) in &froms {
                if known_coords.contains_key(target) {
                    continue;
                }

                for (neighbor, offset) in neighbors {
                    if known_coords.contains_key(neighbor) {
                        known_coords.insert(
                            *target,
                            P {
                                x: known_coords[neighbor].x + offset.x,
                                y: known_coords[neighbor].y + offset.y,
                            },
                        );
                    }
                }
            }

            for (target, (a, b)) in &betweens {
                if known_coords.contains_key(target) {
                    continue;
                }

                if known_coords.contains_key(a) && known_coords.contains_key(b) {
                    let target_x = (known_coords[a].x + known_coords[b].x) / 2;
                    let target_y = (known_coords[a].y + known_coords[b].y) / 2;
                    known_coords.insert(
                        target,
                        P {
                            x: target_x,
                            y: target_y,
                        },
                    );
                }
            }
        }

        println!("{:?}", known_coords["SHOVEL"]);
    } else {
    }
}
