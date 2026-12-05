use std::fs::read_to_string;
use std::collections::HashMap;

fn main() {
    let part = std::env::args().nth(1).unwrap().parse::<i32>().unwrap();

    // r 6 1 2 3 4 5
    // o 5 6 1 2 3 4
    // y 4 5 6 1 2 3
    // g 3 4 5 6 1 2
    // b 2 3 4 5 6 1
    // v 1 2 3 4 5 6
    let distance: [[u32; 6]; 6] = [
    //   r  o  y  g  b  v
        [6, 1, 2, 3, 4, 5],
        [5, 6, 1, 2, 3, 4],
        [4, 5, 6, 1, 2, 3],
        [3, 4, 5, 6, 1, 2],
        [2, 3, 4, 5, 6, 1],
        [1, 2, 3, 4, 5, 6]
    ];

    let program = read_to_string("02/input.txt").expect("File read error");

    let ch_to_i: HashMap<char, usize> = HashMap::from(
        [
            ('r', 0), ('o', 1), ('y', 2),
            ('g', 3), ('b', 4), ('v', 5)
        ]
    );

    let mut total_distance = 0;

    let mut prev_waypoint = 'r';

    if part == 1 {
        for waypoint in program.chars() {
            total_distance += distance[ch_to_i[&prev_waypoint]][ch_to_i[&waypoint]];
            prev_waypoint = waypoint;
        }
    } else {
        let mut waypoint_counts: HashMap<char, u32> = HashMap::new();

        waypoint_counts.entry(prev_waypoint)
            .and_modify(|count| *count += 1)
            .or_insert(1);

        for waypoint in program.chars() {
            waypoint_counts.entry(waypoint)
                .and_modify(|count| *count += 1)
                .or_insert(1);
        }
        
        total_distance += waypoint_counts.get(&prev_waypoint).unwrap() * 6 - 6;

        for waypoint in ['v', 'b', 'g', 'y', 'o'] {
            let curr_waypoint_count = waypoint_counts.get(&waypoint).copied().unwrap_or_default();
            

            if curr_waypoint_count > 0 {
                total_distance += distance[ch_to_i[&prev_waypoint]][ch_to_i[&waypoint]];

                total_distance += curr_waypoint_count * 6 - 6;

                prev_waypoint = waypoint;
            }
        }

    }

    println!("{}", total_distance);
}