#![feature(ascii_char)]
#![feature(ascii_char_variants)]

const TREE: std::ascii::Char = std::ascii::Char::NumberSign;

fn main() {
    let path = std::env::args()
        .nth(1)
        .expect("usage: provide the input file path as the first argument");

    let input =
        std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {path}: {e}"));

    for input in input.split("\n\n") {
        let map = input
            .lines()
            .map(|line| {
                line.chars()
                    .map(|c| std::ascii::Char::from_u8(c as u8).unwrap())
                    .collect::<Vec<_>>()
            })
            .collect::<Vec<_>>();

        assert!(!map.is_empty());
        assert_eq!(map.len(), map[0].len());

        let sz = map.len();

        let is_tree = |x: usize, y: usize| -> bool { map[y][x] == TREE };

        let mut square_count = 0;
        for y in 0..sz - 1 {
            for x in 0..sz - 1 {
                if !is_tree(x, y) {
                    continue;
                }
                for w in 1..sz - x.max(y) {
                    if is_tree(x + w, y) && is_tree(x, y + w) && is_tree(x + w, y + w) {
                        square_count += 1;
                    }
                }
            }
        }

        println!("{square_count}");
    }
}
