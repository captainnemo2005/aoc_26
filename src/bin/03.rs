use std::collections::HashSet;

#[aoc::main(03)]
fn main(input: &str) -> (usize, usize) {
    let (mut p1, mut p2) = (0, 0);
    let mut forrest: HashSet<(i64, i64)> = HashSet::new();

    let dim = input.lines().count() as i64;

    for (row, line) in input.lines().enumerate() {
        for (col, ch) in line.chars().enumerate() {
            if ch == '#' {
                forrest.insert((row as i64, col as i64));
            }
        }
    }

    for tree in forrest.iter() {
        for dr in 1..=dim {
            for dc in 0..dim {
                if [
                    (tree.0 + dr, tree.1 + dc),
                    (tree.0 - dc, tree.1 + dr),
                    (tree.0 + dr - dc, tree.1 + dc + dr),
                ]
                .iter()
                .all(|p| forrest.contains(p))
                {
                    p2 += 1;
                    if dc == 0 {
                        p1 += 1;
                    }
                }
            }
        }
    }

    (p1, p2)
}
