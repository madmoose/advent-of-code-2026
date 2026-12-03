fn main() {
    let path = std::env::args()
        .nth(1)
        .expect("usage: provide the input file path as the first argument");

    let input =
        std::fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {path}: {e}"));

    let map = |c: char| match c {
        'r' => 0,
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        _ => unreachable!(),
    };

    let order = |c: char| match c {
        'r' => 0,
        'v' => 1,
        'b' => 2,
        'g' => 3,
        'y' => 4,
        'o' => 5,
        _ => unreachable!(),
    };

    let waypoints = "roygbv".chars().map(map).collect::<Vec<u8>>();

    for line in input.lines() {
        let mut program = line.chars().collect::<Vec<char>>();

        program.sort_by_key(|&c| order(c));

        let program = program.into_iter().map(map).collect::<Vec<u8>>();

        let mut pos = 0;

        for next_waypoint in program {
            let cur = waypoints[pos % 6];
            let way = ((next_waypoint + 6).strict_sub(cur + 1)) % 6 + 1;

            pos += way as usize;
        }

        println!("{pos}");
    }
}
