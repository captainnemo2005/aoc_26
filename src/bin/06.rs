use std::collections::{HashMap, HashSet, VecDeque};

use itertools::Itertools;

/// Lights pinned to fixed coordinates; they decide the grid's orientation.
const PINS: [(&str, (i64, i64)); 3] = [("1", (47, 30)), ("2", (29, 59)), ("3", (56, 35))];
const TARGET: &str = "2026";

/// The 8 ways to rotate / flip a grid position (row, col).
const ORIENTATIONS: [fn(i64, i64) -> (i64, i64); 8] = [
    |r, c| (r, c),
    |r, c| (c, r),
    |r, c| (-r, c),
    |r, c| (r, -c),
    |r, c| (-r, -c),
    |r, c| (-c, r),
    |r, c| (c, -r),
    |r, c| (-c, -r),
];

#[aoc::main(06)]
fn main(input: &str) -> (String, String) {
    let mut points_map: HashMap<&str, HashSet<&str>> = HashMap::new();

    for line in input.lines() {
        let (f, t) = line.split_once('-').unwrap();
        for tmp in t.split(',') {
            points_map.entry(f).or_default().insert(tmp);
            points_map.entry(tmp).or_default().insert(f);
        }
    }
    let corners = points_map
        .iter()
        .filter(|(_, v)| v.len() == 2)
        .map(|(&k, _)| k)
        .collect_vec();

    // dist_list[p][i] = hops from corners[i] to point p.
    let mut dist_list: HashMap<&str, Vec<i64>> = HashMap::new();
    for &corner in &corners {
        let mut seen = HashSet::from([corner]);
        let mut queue = VecDeque::from([(corner, 0)]);

        while let Some((p, step)) = queue.pop_front() {
            dist_list.entry(p).or_default().push(step);
            for &n_point in &points_map[p] {
                if seen.insert(n_point) {
                    queue.push_back((n_point, step + 1));
                }
            }
        }
    }

    // Part 1: the light that is the same distance from every corner.
    let p1 = dist_list
        .iter()
        .find(|(_, v)| v.iter().all_equal())
        .map(|(&k, _)| k)
        .unwrap()
        .to_string();

    // Part 2: unfold the grid. Corner 0 is (row 0, col 0). The nearest other
    // corner `b` lies along the same edge, `side` hops away (the far one is 2 * side).
    let (b, side) = (1..corners.len())
        .map(|i| (i, dist_list[corners[0]][i]))
        .min_by_key(|&(_, d)| d)
        .unwrap();

    // From corner 0: d0 = row + col. From corner b: db = row + (side - col).
    let grid_pos = |p: &str| {
        let (d0, db) = (dist_list[p][0], dist_list[p][b]);
        ((d0 + db - side) / 2, (d0 - db + side) / 2)
    };

    // Try each orientation, shift it so light 1 sits on its pin,
    // and keep the one where every pinned light lands on its spot.
    let p2 = ORIENTATIONS
        .iter()
        .find_map(|turn| {
            let place = |p: &str| {
                let (r, c) = grid_pos(p);
                turn(r, c)
            };
            let (pin_id, (pin_x, pin_y)) = PINS[0];
            let (x, y) = place(pin_id);
            let (dx, dy) = (pin_x - x, pin_y - y);
            let place = |p: &str| {
                let (x, y) = place(p);
                (x + dx, y + dy)
            };

            PINS.iter()
                .all(|&(id, spot)| place(id) == spot)
                .then(|| place(TARGET))
        })
        .map(|(x, y)| format!("{x},{y}"))
        .unwrap();

    (p1, p2)
}
