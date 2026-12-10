use std::{
    cmp::Reverse,
    collections::{BinaryHeap, HashMap, VecDeque},
    fmt,
    str::FromStr,
};

#[aoc::main(10)]
fn main(input: &str) -> (usize, usize) {
    let mut p1 = 1;
    let regions: Vec<Region> = input.split("\n\n").map(|s| s.parse().unwrap()).collect();

    for region in &regions {
        let moves: usize = region
            .starts
            .iter()
            .map(|start| find_shelter(region, *start))
            .sum();
        p1 *= moves;
    }

    let p2 = regions.iter().map(broadcast).product();
    (p1, p2)
}
fn find_shelter(region: &Region, start: (isize, isize)) -> usize {
    let mut distances = HashMap::from([(start, 0)]);
    let mut queue = VecDeque::from([start]);
    while let Some(pos) = queue.pop_front() {
        let distance = distances[&pos];
        if matches!(region.tiles[&pos], Tile::Shelter) {
            return distance;
        }
        for (dr, dc) in [(0, 1), (1, 0), (0, -1), (-1, 0)] {
            let next = (pos.0 + dr, pos.1 + dc);
            if (0..region.max_row).contains(&next.0)
                && (0..region.max_col).contains(&next.1)
                && !matches!(region.tiles[&next], Tile::Crystal)
                && !distances.contains_key(&next)
            {
                distances.insert(next, distance + 1);
                queue.push_back(next);
            }
        }
    }
    panic!("no shelter reachable from {start:?}");
}

fn broadcast(region: &Region) -> usize {
    let to_shelter = shelter_distances(region);
    // Lower bound on instructions left: the farthest robot needs at least that many.
    let h = |robots: &[(isize, isize)]| robots.iter().map(|p| to_shelter[p]).max().unwrap();

    let start = region.starts.clone();
    let mut best = HashMap::from([(start.clone(), 0)]);
    let mut heap = BinaryHeap::from([Reverse((h(&start), 0, start))]);
    while let Some(Reverse((_, steps, robots))) = heap.pop() {
        if steps > best[&robots] {
            continue;
        }
        if h(&robots) == 0 {
            return steps;
        }
        for (dr, dc) in [(0, 1), (1, 0), (0, -1), (-1, 0)] {
            let next: Vec<_> = robots
                .iter()
                .map(|&(r, c)| {
                    let moved = (r + dr, c + dc);
                    match region.tiles.get(&moved) {
                        Some(Tile::Crystal) | None => (r, c),
                        Some(_) => moved,
                    }
                })
                .collect();
            if best.get(&next).is_none_or(|&s| steps + 1 < s) {
                best.insert(next.clone(), steps + 1);
                heap.push(Reverse((steps + 1 + h(&next), steps + 1, next)));
            }
        }
    }
    panic!("robots can never all be in shelters at once");
}

fn shelter_distances(region: &Region) -> HashMap<(isize, isize), usize> {
    let mut dist: HashMap<_, _> = region
        .tiles
        .iter()
        .filter(|(_, t)| matches!(t, Tile::Shelter))
        .map(|(&p, _)| (p, 0))
        .collect();
    let mut queue: VecDeque<_> = dist.keys().copied().collect();
    while let Some(pos) = queue.pop_front() {
        let d = dist[&pos];
        for (dr, dc) in [(0, 1), (1, 0), (0, -1), (-1, 0)] {
            let next = (pos.0 + dr, pos.1 + dc);
            if matches!(region.tiles.get(&next), Some(t) if !matches!(t, Tile::Crystal))
                && !dist.contains_key(&next)
            {
                dist.insert(next, d + 1);
                queue.push_back(next);
            }
        }
    }
    dist
}

impl FromStr for Region {
    type Err = String;

    fn from_str(input: &str) -> Result<Self, Self::Err> {
        let mut tiles = HashMap::new();
        let max_r = input.lines().count() as isize;
        let max_c = input.lines().last().unwrap().chars().count() as isize;
        let mut starts = Vec::new();
        for (row, line) in input.lines().enumerate() {
            for (col, ch) in line.chars().enumerate() {
                let tile = match ch {
                    '.' => Tile::Path,
                    '#' => Tile::Crystal,
                    '@' => {
                        starts.push((row as isize, col as isize));
                        Tile::Robot
                    }
                    'S' => Tile::Shelter,
                    _ => return Err(format!("unknown character {ch:?} at ({row}, {col})")),
                };
                tiles.insert((row as isize, col as isize), tile);
            }
        }
        Ok(Region::new(tiles, max_r, max_c, starts))
    }
}

impl fmt::Display for Region {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let max_row = self.tiles.keys().map(|&(r, _)| r).max().unwrap_or(-1);
        let max_col = self.tiles.keys().map(|&(_, c)| c).max().unwrap_or(-1);
        for row in 0..=max_row {
            if row > 0 {
                writeln!(f)?;
            }
            for col in 0..=max_col {
                match self.tiles.get(&(row, col)) {
                    Some(tile) => write!(f, "{tile}")?,
                    None => write!(f, " ")?,
                }
            }
        }
        Ok(())
    }
}

impl fmt::Display for Tile {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let ch = match self {
            Tile::Path => '.',
            Tile::Crystal => '#',
            Tile::Robot => '@',
            Tile::Shelter => 'S',
        };
        write!(f, "{ch}")
    }
}

#[derive(Debug)]
struct Region {
    tiles: HashMap<(isize, isize), Tile>,
    max_row: isize,
    max_col: isize,
    starts: Vec<(isize, isize)>,
}
impl Region {
    fn new(
        tiles: HashMap<(isize, isize), Tile>,
        max_row: isize,
        max_col: isize,
        starts: Vec<(isize, isize)>,
    ) -> Self {
        Self {
            tiles,
            max_row,
            max_col,
            starts,
        }
    }
}
#[derive(Debug)]
enum Tile {
    Path,
    Crystal,
    Robot,
    Shelter,
}
