use std::collections::{HashMap, HashSet};
use std::fs::read_to_string;
use std::ops::Add;

fn main() {
    let part = std::env::args().nth(1).unwrap().parse::<i32>().unwrap();

    let map = read_to_string("03/input.txt").expect("File not found");
    let mut squares_count: u32 = 0;

    if part == 1 {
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
    } else {
        let mut trees_exist: HashSet<(usize, usize)> = HashSet::new();
        let mut trees_ordered: Vec<(usize, usize)> = Vec::new();

        for (i, line) in map.lines().enumerate() {
            for (j, char) in line.chars().enumerate() {
                if char == '#' {
                    trees_exist.insert((i, j));
                    trees_ordered.push((i, j));
                }
            }
        }

        for (left_idx, (i, j)) in trees_ordered.iter().enumerate() {
            for (i2, j2) in trees_ordered.iter().skip(left_idx + 1) {
                if let Some(edge_len_horizontal) = j2.checked_sub(*j)
                    && edge_len_horizontal > 0
                    && let Some(edge_len_vertical) = i2.checked_sub(*i)
                {
                    if let (i3, Some(j3)) =
                        (i.add(edge_len_horizontal), j.checked_sub(edge_len_vertical))
                        && let (i4, Some(j4)) = (
                            i2.add(edge_len_horizontal),
                            j2.checked_sub(edge_len_vertical),
                        )
                    {
                        if trees_exist.contains(&(i3, j3)) && trees_exist.contains(&(i4, j4)) {
                            squares_count += 1;
                        }
                    }
                }
            }
        }
    }

    println!("{}", squares_count);
}
