use itertools::Itertools;

/// Char at 0-indexed position `i` of the grown password, without building it.
///
/// Step k appends the reversed `k` chars at indices `k-1..2k-1`. That block
/// starts at `seed.len() + (k-1)k/2`, and its j-th char is a copy of index
/// `2k - 2 - j`. So we keep jumping back to the source index until we land
/// inside the seed. Each jump takes i down to roughly sqrt(i), so it's fast.
fn char_at(seed: &[char], mut i: usize) -> char {
    while i >= seed.len() {
        let n = i - seed.len(); // position within the appended part
        // Find the step k whose block contains n: (k-1)k/2 <= n < k(k+1)/2.
        let mut k = ((((8 * n + 1) as f64).sqrt() + 1.0) / 2.0) as usize;
        while (k - 1) * k / 2 > n {
            k -= 1;
        }
        while k * (k + 1) / 2 <= n {
            k += 1;
        }
        let j = n - (k - 1) * k / 2;
        i = 2 * k - 2 - j;
    }
    seed[i]
}

/// `length` chars of the password from 1-indexed position `start + offset`.
fn password(seed: &str, start: usize, length: usize, offset: usize) -> String {
    let seed = seed.chars().collect_vec();
    let start = start + offset - 1;
    (start..start + length).map(|i| char_at(&seed, i)).collect()
}

#[aoc::main(08)]
fn main(input: &str) -> (String, String) {
    let mut values = input.lines().map(|line| line.split_once(": ").unwrap().1);
    let seed = values.next().unwrap();
    let start: usize = values.next().unwrap().parse().unwrap();
    let length: usize = values.next().unwrap().parse().unwrap();

    let p1 = password(seed, start, length, 0);
    let p2 = password(seed, start, length, 100_000_000_000_000);

    (p1, p2)
}
