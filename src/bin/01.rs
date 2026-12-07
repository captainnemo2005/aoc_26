/// Insert `item` into a 3-slot leaderboard kept sorted so that `better(top[0], top[1])` holds.
fn push_top3(top: &mut [(u32, usize); 3], item: (u32, usize), better: impl Fn(u32, u32) -> bool) {
    if !better(item.0, top[2].0) {
        return;
    }
    top[2] = item;
    if better(top[2].0, top[1].0) {
        top.swap(1, 2);
        if better(top[1].0, top[0].0) {
            top.swap(0, 1);
        }
    }
}

#[aoc::main(01)]
fn main(input: &str) -> (usize, usize) {
    // Values are all 3-digit numbers, so a flat array replaces the HashMap.
    let mut counts = [0u32; 1000];
    let mut n = 0;
    for &b in input.as_bytes() {
        if b == b'\n' {
            counts[n] += 1;
            n = 0;
        } else {
            n = n * 10 + (b - b'0') as usize;
        }
    }
    counts[n] += 1;

    // One pass picks both the 3 most and 3 least frequent values; no sorting.
    // Placeholder value 1 keeps the product right if there are fewer than 3 distinct values.
    let mut most = [(0, 1); 3];
    let mut least = [(u32::MAX, 1); 3];
    for (value, &c) in counts.iter().enumerate() {
        if c != 0 {
            push_top3(&mut most, (c, value), |a, b| a > b);
            push_top3(&mut least, (c, value), |a, b| a < b);
        }
    }

    let p1 = most.iter().map(|&(_, v)| v).product();
    let p2 = least.iter().map(|&(_, v)| v).product();
    (p1, p2)
}
