use itertools::Itertools;

#[aoc::main(09)]
fn main(input: &str) -> (usize, usize) {
    let (mut p1, mut p2) = (0, 0);
    let tiles = input
        .lines()
        .map(|l| {
            let (l, r) = l.split_once(',').unwrap();
            (l.parse::<isize>().unwrap(), r.parse::<isize>().unwrap())
        })
        .collect_vec();

    p1 = tiles
        .iter()
        .tuple_combinations()
        .map(|(a, b)| ((a.0 - b.0).abs() + 1) * ((a.1 - b.1).abs() + 1))
        .max()
        .unwrap() as usize;

    (p1, p2)
}
