use std::collections::HashSet;

#[derive(Debug, Copy, Clone)]
enum Button {
    Append(u32),
    Mul(u32),
    Div(u32),
    Replace(u32, u32),
    Oct,
    Bksp,
}

fn main() {
    let path = std::env::args()
        .nth(1)
        .expect("usage: provide the input file path as the first argument");

    let input =
        std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {path}: {e}"));

    let mut buttons = Vec::new();
    for s in input.split_ascii_whitespace() {
        let button = parse_button(s);

        buttons.push(button);
    }

    let mut results = HashSet::new();
    results.insert(0);

    loop {
        let previous_result_count = results.len();

        let mut new_results = HashSet::new();
        for v in results.iter().copied() {
            for button in buttons.iter().copied() {
                let v = apply(button, v);
                if v < 10000 {
                    new_results.insert(v);
                }
            }
        }
        results.extend(new_results);

        if previous_result_count == results.len() {
            break;
        }
    }

    println!("{}", results.iter().sum::<u32>());
}

fn apply(button: Button, value: u32) -> u32 {
    match button {
        Button::Append(n) => 10 * value + n,
        Button::Mul(n) => value * n,
        Button::Div(n) => value / n,
        Button::Replace(from, to) => {
            let s = value.to_string();
            let from = from.to_string();
            let to = to.to_string();
            s.replace(&from, &to).parse().unwrap()
        }
        Button::Oct => format!("{value:o}").parse().unwrap(),
        Button::Bksp => value / 10,
    }
}

fn parse_digit(s: &str) -> Option<(u32, &str)> {
    let mut chars = s.chars();
    let d = chars.next()?.to_digit(10)?;
    Some((d, chars.as_str()))
}

fn parse_button(s: &str) -> Button {
    let mut s = s.strip_circumfix('[', ']').expect("expected `[` and `]`");

    if let Some((n1, s_)) = parse_digit(s) {
        s = s_;

        if let Some(s_) = s.strip_prefix("->") {
            s = s_;

            let (n2, _) = parse_digit(s).expect("expected digit after `->`");

            return Button::Replace(n1, n2);
        }

        assert!(s.is_empty());
        return Button::Append(n1);
    }

    if let Some(s_) = s.strip_prefix("*") {
        s = s_;

        let (n, _) = parse_digit(s).expect("expected digit after `*`");

        return Button::Mul(n);
    }

    if let Some(s_) = s.strip_prefix("/") {
        s = s_;

        let (n, _) = parse_digit(s).expect("expected digit after `/`");

        return Button::Div(n);
    }

    if s.starts_with("oct") {
        return Button::Oct;
    }

    if s.starts_with("bksp") {
        return Button::Bksp;
    }

    todo!()
}
