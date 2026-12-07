use itertools::Itertools;
use std::{collections::HashSet, iter};

#[aoc::main(04)]
fn main(input: &str) -> (usize, usize) {
    let p1: usize = input.lines().map(min_size).sum();
    let one_line_input = input.lines().join("");

    let p2 = min_size(&one_line_input);
    (p1, p2)
}

/// Smallest row width at which every column holds at most one color ('?' matches anything).
fn min_size(line: &str) -> usize {
    let chars: Vec<char> = line.chars().collect_vec();
    (1..=chars.len())
        .find(|&size| {
            let chars_2d: Vec<Vec<char>> = chunk_and_pad(&chars, size, '?');
            transpose(&chars_2d).iter().all(|col| {
                let mut unique = col.iter().collect::<HashSet<_>>();
                unique.insert(&'?');
                unique.len() <= 2
            })
        })
        .unwrap_or(0)
}

fn chunk_and_pad<T: Clone>(vec: &[T], chunk_size: usize, pad_value: T) -> Vec<Vec<T>> {
    vec.chunks(chunk_size)
        .map(|chunk| {
            chunk
                .iter()
                .cloned()
                .chain(iter::repeat(pad_value.clone()))
                .take(chunk_size)
                .collect()
        })
        .collect()
}

fn transpose<T: Clone>(grid: &[Vec<T>]) -> Vec<Vec<T>> {
    if grid.is_empty() || grid[0].is_empty() {
        return Vec::new();
    }

    let cols = grid[0].len();
    (0..cols)
        .map(|c| grid.iter().map(|row| row[c].clone()).collect())
        .collect()
}
