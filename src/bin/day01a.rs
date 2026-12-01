#![feature(slice_partial_sort_unstable)]

fn main() {
    let path = std::env::args()
        .nth(1)
        .expect("usage: provide the input file path as the first argument");

    let input =
        std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {path}: {e}"));

    let mut input = input
        .lines()
        .map(|line| line.parse::<u16>().unwrap())
        .collect::<Vec<_>>();

    input.sort_unstable();

    let mut counts = input
        .chunk_by(|a, b| a == b)
        .map(|c| (c[0], c.len() as u16))
        .collect::<Vec<_>>();

    assert!(
        counts.len() >= 3,
        "expected at least 3 distinct values, got {}",
        counts.len()
    );

    counts.partial_sort_unstable_by_key(..3, |&(_, cnt)| std::cmp::Reverse(cnt));

    println!(
        "{}",
        counts.iter().take(3).fold(1, |acc, x| acc * (x.0 as u64))
    );
}
