use itertools::Itertools;

const ILLEGIBLE: char = '?';

pub fn solve(input: &str) -> i64 {
    let barcode = input.replace("\n", "");

    for k in 1..=barcode.len() {
        if _check_instruction_size(&barcode, k) {
            return k as i64;
        }
    }

    panic!("No match.")
}

fn _check_instruction_size(barcode: &str, k: usize) -> bool {
    // If the barcode can be split into chunks of size `k` where no chunks have
    // conflicting characters at any index, then a valid instruction of size `k`
    // must exist.
    let mut slots: Vec<Option<char>> = [None].repeat(k);

    for chunk in &barcode.chars().chunks(k) {
        for (index, chr) in chunk.enumerate() {
            if chr == ILLEGIBLE {
                continue;
            } else if slots[index] == None {
                slots[index] = Some(chr);
            } else if slots[index] != Some(chr) {
                return false;
            }
        }
    }

    return true;
}
