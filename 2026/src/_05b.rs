use crate::_05a;
use std::collections::HashMap;
use std::collections::HashSet;

const _MAX_DISPLAY_LEN: usize = 4;

pub fn solve(input: &str) -> i64 {
    let commands = _05a::parse_microwave(input);

    let mut reachable_displays: HashSet<String> = HashSet::new();
    let initial_display = String::from("0");
    _solve(&initial_display, &mut reachable_displays, &commands);

    return _05a::sum_displays(&reachable_displays);
}

fn _solve(
    display: &str,
    seen_displays: &mut HashSet<String>,
    commands: &HashMap<&str, _05a::CommandFunc>,
) {
    if seen_displays.contains(&display.to_string()) {
        return;
    } else {
        seen_displays.insert(display.to_string());
        for cmd_func in commands.values() {
            let next_display = cmd_func(display);
            if next_display.len() <= _MAX_DISPLAY_LEN {
                _solve(&next_display, seen_displays, commands);
            }
        }
    }
}
