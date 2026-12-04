#![feature(ascii_char)]
#![feature(ascii_char_variants)]

use core::ascii;

fn main() {
    let path = std::env::args()
        .nth(1)
        .expect("usage: provide the input file path as the first argument");

    let input =
        std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {path}: {e}"));

    let input = input.replace("\n", "");

    let mut total = 0;
    for damaged_barcode in input.lines() {
        let damaged_barcode = damaged_barcode.as_ascii().unwrap();
        let len = find_matching_instruction_len(damaged_barcode);
        total += len;
    }
    println!("{total}");
}

fn find_matching_instruction_len(damaged_barcode: &[ascii::Char]) -> usize {
    for len in 1..=damaged_barcode.len() {
        if try_match_length(damaged_barcode, len) {
            return len;
        }
    }
    unreachable!()
}

fn try_match_length(damaged_barcode: &[ascii::Char], pattern_len: usize) -> bool {
    assert!(pattern_len > 0);

    let mut pattern = vec![ascii::Char::QuestionMark; pattern_len];

    for chunk in damaged_barcode.chunks(pattern_len) {
        for i in 0..chunk.len() {
            if chunk[i] == ascii::Char::QuestionMark {
                continue;
            }
            if pattern[i] == ascii::Char::QuestionMark {
                pattern[i] = chunk[i];
            } else if pattern[i] != chunk[i] {
                return false;
            }
        }
    }

    true
}
