use itertools;
use itertools::Itertools;
use regex::Regex;
use std::collections::HashSet;

const ILLEGIBLE: char = '?';

pub fn solve(input: &str) -> i64 {
    let mut min_instructions: Vec<(&str, String)> = Vec::new();

    for barcode in input.lines() {
        min_instructions.push((barcode, _solve_one(barcode)));
    }

    let total_instructions: usize = min_instructions
        .iter()
        .map(|code_and_inst| code_and_inst.1.len())
        .sum();
    return total_instructions as i64;
}

fn _solve_one(barcode: &str) -> String {
    let barcode_regex = _barcode_regex(barcode);
    let barcode_chars = _barcode_unique_known_chars(barcode);

    if barcode_chars.len() == 0 {
        // Oops, all wildcards!
        return "r".to_string();
    }

    for k in 1..=barcode.len() {
        for instruction_chars in _permutations_with_replacement(&barcode_chars, k) {
            let instruction = String::from_iter(instruction_chars.iter());
            let multiplier = barcode.len() / instruction.len() + 1;
            let repeated_instruction = instruction.repeat(multiplier);
            if barcode_regex.is_match(&repeated_instruction) {
                return instruction;
            }
        }
    }

    panic!("Nothing found for '{barcode}'.")
}

fn _barcode_regex(barcode: &str) -> Regex {
    // Match the start of the string. Ignore extra trailing chars.
    let pattern = format!("^{}", barcode.replace(ILLEGIBLE, "."));
    return Regex::try_from(pattern).unwrap();
}

fn _barcode_unique_known_chars(barcode: &str) -> Vec<char> {
    let set: HashSet<char> = barcode.chars().collect();
    return set.iter().filter(|c| **c != ILLEGIBLE).cloned().collect();
}

fn _permutations_with_replacement(
    chars: &Vec<char>,
    k: usize,
) -> itertools::MultiProduct<std::vec::IntoIter<char>> {
    return itertools::repeat_n(chars.clone(), k).multi_cartesian_product();
}
