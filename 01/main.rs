use std::collections::HashMap;
use std::fs::read_to_string;

fn main() {
    let mut ids: HashMap<&str, i32> = HashMap::new();

    let part = std::env::args().nth(1).unwrap().parse::<i32>().unwrap();

    let contents = read_to_string("01/input.txt").expect("Failed to read input file");

    for line in contents.lines() {
        ids.entry(line).and_modify(|count| *count += 1).or_insert(1);
    }

    let mut id_iter = ids.iter();
    let mut top_three_kinda: [(&&str, &i32); 4] = [
        id_iter.next().unwrap(),
        id_iter.next().unwrap(),
        id_iter.next().unwrap(),
        id_iter.next().unwrap(),
    ];

    if part == 1 {
        top_three_kinda.sort_by(|a, b| b.1.cmp(a.1));
    } else {
        top_three_kinda.sort_by(|a, b| a.1.cmp(b.1));
    }

    for (id, count) in id_iter {
        if part == 1 && count > top_three_kinda[3].1 {
            top_three_kinda[3] = (id, count);
            top_three_kinda.sort_by(|a, b| b.1.cmp(a.1));
        } else if part == 2 && count < top_three_kinda[3].1 {
            top_three_kinda[3] = (id, count);
            top_three_kinda.sort_by(|a, b| a.1.cmp(b.1));
        }
    }

    let top_three = &top_three_kinda[0..3];

    println!("Top three IDs:");
    for (id, count) in top_three {
        println!("{}: {}", id, count);
    }
    println!(
        "Top three IDs multiplied: {}",
        top_three
            .iter()
            .map(|(id, _)| (**id).parse::<i32>().unwrap())
            .product::<i32>()
    );
}
