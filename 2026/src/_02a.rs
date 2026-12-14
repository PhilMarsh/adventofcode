use std::collections::HashMap;

pub const PATTERN: &str = "roygbv";

pub fn solve(input: &str) -> i64 {
    let pattern_modulos = _pattern_modulos();
    let pattern_len: i64 = PATTERN.len() as i64;

    let mut location: i64 = 0;
    for opcode in input.chars() {
        let Some(next_mod) = pattern_modulos.get(&opcode) else {
            panic!("Invalid opcode {opcode}");
        };
        let current_mod = location % pattern_len;
        let mut jump = next_mod - current_mod;
        if jump <= 0 {
            jump += pattern_len;
        }
        location += jump;
    }

    return location;
}

fn _pattern_modulos() -> HashMap<char, i64> {
    let mut modulos = HashMap::new();

    for (index, char) in PATTERN.chars().enumerate() {
        modulos.insert(char, index as i64);
    }

    return modulos;
}
