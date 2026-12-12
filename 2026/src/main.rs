mod _01a;
mod _01b;

use std::collections::HashMap;

fn main() {
    let solutions = HashMap::from([
        ("01a", _01a::solve as fn(&str) -> i64),
        ("01b", _01b::solve),
        // TODO...
    ]);

    let args: Vec<String> = std::env::args().collect();
    let day = args[1].as_str();
    let part = args[2].as_str();

    let solution_name = &format!("{day}{part}");
    let input_file = &format!("inputs/{day}.in");
    let Ok(input_data) = std::fs::read_to_string(input_file) else {
        panic!("\n\n*** Invalid input file: '{input_file}'\n\n");
    };

    let solution_func = solutions[solution_name.as_str()];
    let result = solution_func(input_data.trim());
    println!("\n\tresult: {result}\n")
}
