use itertools::Itertools;

#[aoc::main(08)]
fn main(input: &str) -> (usize, usize) {
    let boxes = input
        .lines()
        .map(|l| {
            l.split(',')
                .map(|c| c.parse::<isize>().unwrap())
                .collect_vec()
        })
        .collect_vec();

    let mut pairs = boxes
        .iter()
        .enumerate()
        .tuple_combinations()
        .map(|((i, a), (j, b))| {
            let dist: isize = a.iter().zip(b).map(|(x, y)| (x - y) * (x - y)).sum();
            (dist, i, j)
        })
        .collect::<Vec<_>>();
    pairs.sort_unstable();

    let n = boxes.len();
    let mut parent: Vec<usize> = (0..n).collect();
    let mut size: Vec<usize> = vec![1; n];
    let mut components = n;
    let (mut p1, mut p2) = (0, 0);
    for (idx, &(_, i, j)) in pairs.iter().enumerate() {
        if union(&mut parent, &mut size, i, j) {
            components -= 1;
            if components == 1 {
                p2 = (boxes[i][0] * boxes[j][0]) as usize;
            }
        }

        if idx + 1 == 1000 {
            let mut circuit_sizes: Vec<usize> = (0..n)
                .filter(|&k| parent[k] == k)
                .map(|k| size[k])
                .collect();
            circuit_sizes.sort_unstable_by(|a, b| b.cmp(a));
            p1 = circuit_sizes[0] * circuit_sizes[1] * circuit_sizes[2];
        }

        if components == 1 {
            break;
        }
    }

    (p1, p2)
}

fn find(parent: &mut Vec<usize>, i: usize) -> usize {
    if parent[i] != i {
        parent[i] = find(parent, parent[i]);
    }
    parent[i]
}

fn union(parent: &mut Vec<usize>, size: &mut Vec<usize>, i: usize, j: usize) -> bool {
    let ri = find(parent, i);
    let rj = find(parent, j);
    if ri == rj {
        return false;
    }
    if size[ri] < size[rj] {
        parent[ri] = rj;
        size[rj] += size[ri];
    } else {
        parent[rj] = ri;
        size[ri] += size[rj];
    }
    true
}
