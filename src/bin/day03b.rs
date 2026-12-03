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

        let is_tree = |x: isize, y: isize| -> bool {
            if x < 0 || y < 0 {
                false
            } else {
                map.get(y as usize)
                    .and_then(|row| row.get(x as usize))
                    .map(|&v| v == TREE)
                    .unwrap_or_default()
            }
        };

        let mut square_count = 0;
        for y in 0..sz - 1 {
            for x in 0..sz - 1 {
                let x0 = x as isize;
                let y0 = y as isize;

                if !is_tree(x0, y0) {
                    continue;
                }

                for w in 1..sz - x {
                    for h in 0..sz - y {
                        let d = (w as isize, h as isize);
                        let x1 = x0 + d.0;
                        let y1 = y0 + d.1;

                        let d = (-d.1, d.0);
                        let x2 = x1 + d.0;
                        let y2 = y1 + d.1;

                        let d = (-d.1, d.0);
                        let x3 = x2 + d.0;
                        let y3 = y2 + d.1;

                        if is_tree(x1, y1) && is_tree(x2, y2) && is_tree(x3, y3) {
                            square_count += 1;
                        }
                    }
                }
            }
        }

        println!("{square_count}");
    }
}
