#[aoc::main(02)]
fn main(input: &str) -> (usize, usize) {
    let (mut p1, mut p2) = (0, 0);
    let colors = ['r', 'o', 'y', 'g', 'b', 'v'];
    let mut current_index = 0; // robot starts on red
    for c in input.chars() {
        let mut next_index = current_index + 1; // always move at least one waypoint
        while colors[next_index % 6] != c {
            next_index += 1;
        }
        p1 += next_index - current_index;
        current_index = next_index;
    }

    // part 2: order doesn't matter, only how many of each color remain
    let mut counts = [0usize; 6];
    for c in input.chars() {
        counts[colors.iter().position(|&x| x == c).unwrap()] += 1;
    }
    let mut cur = 0; // start on red
    for _ in 0..counts.iter().sum::<usize>() {
        // distance d lands on (cur + d) % 6; take the largest d still available
        let d = (1..=6).rev().find(|d| counts[(cur + d) % 6] > 0).unwrap();
        cur = (cur + d) % 6;
        counts[cur] -= 1;
        p2 += d;
    }
    (p1, p2)
}
