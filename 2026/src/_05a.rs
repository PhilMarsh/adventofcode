use itertools;
use itertools::Itertools;
use regex::Captures;
use regex::Regex;
use std::collections::HashMap;
use std::collections::HashSet;

pub fn solve(input: &str) -> i64 {
    let commands = parse_microwave(input);

    let mut reachable_displays: HashSet<String> = HashSet::new();
    for k in 0..=3 {
        for cmd_seq in _permutations_with_replacement(&commands.values().collect(), k) {
            let mut display = String::from("0");
            for cmd_func in cmd_seq {
                display = cmd_func(&display);
            }
            reachable_displays.insert(display);
        }
    }

    return sum_displays(&reachable_displays);
}

pub fn parse_microwave(input: &str) -> HashMap<&str, Box<dyn Fn(&str) -> String + '_>> {
    let mut commands = HashMap::new();

    for cmd_str in input.split(" ") {
        for (cmd_regex_pattern, make_cmd) in _COMMAND_REGEX_PATTERNS_AND_MAKERS {
            let cmd_regex = Regex::new(cmd_regex_pattern).unwrap();
            if let Some(cmd_captures) = cmd_regex.captures(cmd_str) {
                commands.insert(cmd_str, make_cmd(cmd_captures));
            }
        }
    }

    return commands;
}

pub type CommandFunc<'a> = Box<dyn Fn(&str) -> String + 'a>;

const _COMMAND_REGEX_PATTERNS_AND_MAKERS: [(&str, fn(Captures) -> CommandFunc); 6] = [
    (_APPEND_REGEX_PATTERN, _make_append),
    (_MULTIPLY_REGEX_PATTERN, _make_multiply),
    (_DIVIDE_REGEX_PATTERN, _make_divide),
    (_REPLACE_REGEX_PATTERN, _make_replace),
    (_OCTAL_REGEX_PATTERN, _make_octal),
    (_BACKSPACE_REGEX_PATTERN, _make_backspace),
];

const _APPEND_REGEX_PATTERN: &str = r"\[(?P<A>\d)\]";
const _MULTIPLY_REGEX_PATTERN: &str = r"\[\*(?P<A>\d)\]";
const _DIVIDE_REGEX_PATTERN: &str = r"\[/(?P<A>\d)\]";
const _REPLACE_REGEX_PATTERN: &str = r"\[(?P<A>\d)->(?P<B>\d)\]";
const _OCTAL_REGEX_PATTERN: &str = r"\[oct\]";
const _BACKSPACE_REGEX_PATTERN: &str = r"\[bksp\]";

fn _make_append(captures: Captures) -> CommandFunc {
    let digit = captures.name("A").unwrap().as_str();
    return Box::new(|display| _append(display, digit));
}

fn _make_multiply(captures: Captures) -> CommandFunc {
    let digit = captures.name("A").unwrap().as_str();
    return Box::new(|display| _multiply(display, digit));
}

fn _make_divide(captures: Captures) -> CommandFunc {
    let digit = captures.name("A").unwrap().as_str();
    return Box::new(|display| _divide(display, digit));
}

fn _make_replace(captures: Captures) -> CommandFunc {
    let old_digit = captures.name("A").unwrap().as_str();
    let new_digit = captures.name("B").unwrap().as_str();
    return Box::new(|display| _replace(display, old_digit, new_digit));
}

fn _make_octal(_captures: Captures) -> CommandFunc {
    return Box::new(_octal);
}

fn _make_backspace(_captures: Captures) -> CommandFunc {
    return Box::new(_backspace);
}

fn _append(display: &str, digit: &str) -> String {
    if display == "0" {
        return String::from(digit);
    } else {
        return String::from(display) + digit;
    }
}

fn _multiply(display: &str, digit: &str) -> String {
    let display_num = _num_for_display(display);
    let digit_num = _num_for_digit(digit);
    return (display_num * digit_num).to_string();
}

fn _divide(display: &str, digit: &str) -> String {
    let display_num = _num_for_display(display);
    let digit_num = _num_for_digit(digit);
    return (display_num / digit_num).to_string();
}

fn _replace(display: &str, old_digit: &str, new_digit: &str) -> String {
    return display.replace(old_digit, new_digit);
}

fn _octal(display: &str) -> String {
    let display_num = _num_for_display(display);
    return format!("{display_num:o}");
}

fn _backspace(display: &str) -> String {
    if display.len() == 1 {
        return String::from("0");
    } else {
        let mut new_display = String::from(display);
        new_display.pop();
        return new_display;
    }
}

fn _num_for_display(display: &str) -> i64 {
    return display.parse::<i64>().unwrap();
}

fn _num_for_digit(digit: &str) -> i64 {
    return digit.parse::<i64>().unwrap();
}

fn _permutations_with_replacement<T: Clone>(
    values: &Vec<T>,
    k: usize,
) -> itertools::MultiProduct<std::vec::IntoIter<T>> {
    return itertools::repeat_n(values.clone(), k).multi_cartesian_product();
}

pub fn sum_displays(displays: &HashSet<String>) -> i64 {
    return displays
        .iter()
        .map(|display| _num_for_display(display))
        .sum();
}
