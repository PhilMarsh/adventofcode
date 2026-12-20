mod _01a;
mod _01b;
mod _02a;
mod _02b;
mod _03a;
mod _03b;
mod _04a;
mod _04b;
mod _05a;
mod _05b;
mod _06a;
// mod _06b;


use std::collections::HashMap;

fn main() {
    let solutions = HashMap::from([
        ("01a", _01a::solve as fn(&str) -> i64),
        ("01b", _01b::solve),
        ("02a", _02a::solve),
        ("02b", _02b::solve),
        ("03a", _03a::solve),
        ("03b", _03b::solve),
        ("04a", _04a::solve),
        ("04b", _04b::solve),
        ("05a", _05a::solve),
        ("05b", _05b::solve),
        ("06a", _06a::solve),
        // ("06b", _06b::solve),
    ]);

    let args: Vec<String> = std::env::args().collect();
    let day = &args[1];
    let part = &args[2];

    let input_data = if args.len() > 3 {
        &args[3]
    } else {
        let input_file = format!("inputs/{day}.in");
        &std::fs::read_to_string(input_file).unwrap()
    };

    let solution_name = format!("{day}{part}");

    let solution_func = solutions[solution_name.as_str()];
    let result = solution_func(input_data.trim());
    println!("\n\tresult: {result}\n")
}
