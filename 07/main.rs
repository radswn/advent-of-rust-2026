use std::{
    collections::{HashMap, HashSet},
    fs::read_to_string,
};

fn gcd(mut a: i64, mut b: i64) -> i64 {
    while b != 0 {
        (a, b) = (b, a % b);
    }
    a.abs()
}

fn main() {
    #[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
    struct P {
        x: i64,
        y: i64,
    }

    impl P {
        fn add(self, o: Self) -> Self {
            Self {
                x: self.x + o.x,
                y: self.y + o.y,
            }
        }

        fn mul(self, c: i64) -> Self {
            Self {
                x: self.x * c,
                y: self.y * c,
            }
        }
    }

    #[derive(Debug, Clone)]
    struct Equation<'a> {
        coeffs: HashMap<&'a str, i64>,
        rhs: P,
    }

    impl<'a> Equation<'a> {
        fn add(mut self, other: Self) -> Self {
            for (id, coeff) in other.coeffs {
                *self.coeffs.entry(id).or_insert(0) += coeff;
            }
            self.coeffs.retain(|_, coeff| *coeff != 0);
            self.rhs = self.rhs.add(other.rhs);
            self
        }

        fn mul(mut self, factor: i64) -> Self {
            for coeff in self.coeffs.values_mut() {
                *coeff *= factor;
            }
            self.rhs = self.rhs.mul(factor);
            self
        }

        fn reduce(mut self) -> Self {
            let divisor = self
                .coeffs
                .values()
                .copied()
                .chain([self.rhs.x, self.rhs.y])
                .fold(0, gcd);

            if divisor > 1 {
                for coeff in self.coeffs.values_mut() {
                    *coeff /= divisor;
                }
                self.rhs.x /= divisor;
                self.rhs.y /= divisor;
            }

            self
        }
    }

    let part = std::env::args().nth(1).unwrap().parse::<i32>().unwrap();

    let instructions = read_to_string("07/input.txt").expect("File read error");

    let mut known_coords: HashMap<&str, P> = HashMap::new();
    let mut betweens: HashMap<&str, HashSet<(&str, &str)>> = HashMap::new();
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
            betweens
                .entry(target)
                .or_default()
                .insert((space_split[3], space_split[5]));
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

            for (target, rules) in &betweens {
                for (a, b) in rules {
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
        }
        println!("{:?}", known_coords["SHOVEL"]);
    } else {
        let mut equations: Vec<Equation> = Vec::new();

        for (node, coords) in &known_coords {
            equations.push(Equation {
                coeffs: HashMap::from([(*node, 1)]),
                rhs: *coords,
            });
        }

        for (node, rules) in &betweens {
            for (a, b) in rules {
                equations.push(Equation {
                    coeffs: HashMap::from([(*node, 2), (*a, -1), (*b, -1)]),
                    rhs: P { x: 0, y: 0 },
                });
            }
        }

        for (node, neighbors) in &froms {
            for (neighbor, offset) in neighbors {
                equations.push(Equation {
                    coeffs: HashMap::from([(*node, 1), (neighbor, -1)]),
                    rhs: *offset,
                });
            }
        }

        let mut next_row = 0;

        let mut all_variables: Vec<&str> = equations
            .iter()
            .flat_map(|eq| eq.coeffs.keys().copied())
            .collect();

        all_variables.sort_unstable_by_key(|&id| (id == "X", !known_coords.contains_key(id), id));
        all_variables.dedup();

        for var in all_variables {
            if let Some(pivot_idx) =
                (next_row..equations.len()).find(|&i| equations[i].coeffs.contains_key(var))
            {
                equations.swap(next_row, pivot_idx);
                let pivot = equations[next_row].clone();
                let p = pivot.coeffs[var];

                for row in &mut equations[next_row + 1..] {
                    if let Some(&q) = row.coeffs.get(var) {
                        *row = row.clone().mul(p).add(pivot.clone().mul(-q)).reduce();
                    }
                }
                next_row += 1;

                if var == "X" {
                    println!("{:?}", pivot);
                }
            }
        }
    }
}
