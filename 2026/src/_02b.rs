use crate::_02a;

use std::collections::HashMap;

pub fn solve(input: &str) -> i64 {
    let rearranged_input = _rearrange(input);
    return _02a::solve(&rearranged_input);
}

fn _rearrange(input: &str) -> String {
    let mut counts = HashMap::new();

    for char in input.chars() {
        let old_count: i32 = match counts.get(&char) {
            Some(&c) => c,
            _ => 0,
        };
        counts.insert(char, old_count + 1);
    }

    let mut rearranged = String::new();
    let mut next_max_index = 6;
    while next_max_index > 0 {
        let real_index = next_max_index % _02a::PATTERN.len();
        let char = _02a::PATTERN.chars().nth(real_index).unwrap();
        let count: i32 = match counts.get(&char) {
            Some(&c) => c,
            _ => 0,
        };
        let char_n_times = String::from(char).repeat(count as usize);
        rearranged.push_str(char_n_times.as_str());

        next_max_index -= 1;
    }

    return rearranged;
}
