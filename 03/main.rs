use std::collections::{HashMap, HashSet};
use std::fs::read_to_string;

fn main() {
    // let part = std::env::args().nth(1).unwrap().parse::<i32>().unwrap();

    let map = read_to_string("03/input.txt").expect("File not found");

    let mut rows_exist: HashMap<usize, HashSet<usize>> = HashMap::new();
    let mut rows_ordered: HashMap<usize, Vec<usize>> = HashMap::new();

    for (i, line) in map.lines().enumerate() {
        for (j, char) in line.chars().enumerate() {
            if char == '#' {
                rows_exist.entry(i).or_default().insert(j);

                rows_ordered.entry(i).or_default().push(j);
            }
        }
    }

    let mut squares_count: u32 = 0;

    for (i, js) in rows_ordered.iter() {
        for (j_id, j) in js.iter().enumerate() {
            for jj in js.iter().skip(j_id + 1) {
                let edge_len = jj - j;

                if rows_exist
                    .get(&(i + edge_len))
                    .is_some_and(|set| set.contains(j) && set.contains(jj))
                {
                    squares_count += 1;
                }
            }
        }
    }

    println!("{}", squares_count);
}
