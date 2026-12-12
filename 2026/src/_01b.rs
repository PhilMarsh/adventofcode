use std::collections::HashMap;

pub fn solve(input: &str) -> i64 {
    let mut counts: HashMap<i64, i32> = HashMap::new();

    for line in input.split("\n") {
        let value: i64 = line.parse().unwrap();
        let old_count: i32 = match counts.get(&value) {
            Some(&c) => c,
            _ => 0,
        };
        counts.insert(value, old_count + 1);
    }

    let mut items: Vec<_> = counts.iter().collect();
    items.sort_by(|a, b| a.1.cmp(b.1));

    for (value, count) in &items[..5] {
        println!("{value}: {count}");
    }

    return items[0].0 * items[1].0 * items[2].0;
}
