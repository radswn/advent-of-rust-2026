use std::fs::read_to_string;

fn main() {
    let part = std::env::args().nth(1).unwrap().parse::<i32>().unwrap();

    let list = read_to_string("04/input.txt").expect("File read error");
    let combined: String;

    let barcodes: Vec<&str> = if part == 1 {
        list.lines().collect()
    } else {
        combined = list.lines().collect::<Vec<_>>().join("");
        vec![combined.as_str()]
    };

    let mut total_instructions_needed = 0;

    for barcode in barcodes {
        let trim_barcode = barcode.trim_matches('?');

        let mut instructions_needed = 1;

        for substring_len in 1..=trim_barcode.len() {
            let mut candidate = trim_barcode
                .chars()
                .take(substring_len)
                .collect::<Vec<char>>();
            let mut all_good = true;

            for (idx, instruction) in trim_barcode.chars().skip(substring_len).enumerate() {
                let og_idx_to_check = idx % substring_len;

                if instruction != candidate[og_idx_to_check] {
                    if candidate[og_idx_to_check] == '?' {
                        candidate[og_idx_to_check] = instruction;
                    } else if instruction == '?' {
                        continue;
                    } else {
                        all_good = false;
                        break;
                    }
                }
            }

            if all_good {
                break;
            }

            instructions_needed += 1;
        }
        total_instructions_needed += instructions_needed;
    }

    println!("{}", total_instructions_needed);
}
