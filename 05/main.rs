use std::{
    collections::{HashMap, HashSet, VecDeque},
    fs::read_to_string,
};

fn main() {
    let part = std::env::args().nth(1).unwrap().parse::<i32>().unwrap();

    let buttons_line = read_to_string("05/input.txt").expect("File read error");

    let buttons: Vec<&str> = buttons_line
        .split(" ")
        .map(|s| s.trim_matches(['[', ']', '\n']))
        .collect();

    let mut microwave: Vec<Box<dyn Fn(&str) -> String>> = Vec::new();

    for button in buttons.iter().copied() {
        match button {
            "oct" => microwave.push(Box::new(|s| {
                let s_u = s.parse::<u32>().unwrap();
                format!("{s_u:o}")
            })),
            "bksp" => microwave.push(Box::new(|s| {
                if s.len() == 1 {
                    String::from("0")
                } else {
                    let mut poppable = String::from(s);
                    poppable.pop();
                    poppable
                }
            })),
            text if text.starts_with("*") => {
                let mut ch_iter = text.chars();
                ch_iter.next();
                let multiplier = ch_iter.as_str().parse::<u32>().unwrap();
                microwave.push(Box::new(move |s| {
                    (s.parse::<u32>().unwrap() * multiplier).to_string()
                }))
            }
            text if text.starts_with("/") => {
                let mut ch_iter = text.chars();
                ch_iter.next();
                let divisor = ch_iter.as_str().parse::<u32>().unwrap();
                microwave.push(Box::new(move |s| {
                    (s.parse::<u32>().unwrap() / divisor).to_string()
                }))
            }
            text if text.contains("->") => {
                let (from, to) = text.split_once("->").unwrap();
                microwave.push(Box::new(move |s| s.replace(from, to)));
            }
            text => microwave.push(Box::new(move |s| {
                if s == "0" {
                    String::from(text)
                } else {
                    format!("{s}{text}")
                }
            })),
        }
    }

    // (number, new_instruction) result
    let mut result_cache: HashMap<(String, usize), String> = HashMap::new();

    let mut combinations: VecDeque<(String, usize, u32)> = VecDeque::new();

    for i in 0..buttons.len() {
        combinations.push_back(("0".to_owned(), i, 0_u32));
    }

    if part == 1 {
        let presses_limit = 3;

        while let Some((number, new_instruction, n_presses)) = combinations.pop_front() {
            if n_presses == presses_limit {
                continue;
            }

            let new_result = result_cache
                .entry((number.clone(), new_instruction))
                .or_insert_with(|| microwave[new_instruction](&number));

            for i in 0..buttons.len() {
                combinations.push_back((new_result.clone(), i, n_presses + 1));
            }
        }
    } else {
        let mut seen: HashSet<String> = HashSet::new();

        while let Some((number, new_instruction, _)) = combinations.pop_front() {
            let new_result = microwave[new_instruction](&number);

            if *new_result == number || (*new_result).len() > 4 || seen.contains(&new_result) {
                continue;
            }

            result_cache.insert((number.clone(), new_instruction), new_result.clone());
            seen.insert(new_result.clone());

            for i in 0..buttons.len() {
                combinations.push_back((new_result.clone(), i, 0));
            }
        }
    }

    let mut reachable_sum = 0;

    for v in result_cache.values().collect::<HashSet<_>>() {
        reachable_sum += v.parse::<i32>().unwrap();
    }

    println!("{reachable_sum}");
}
