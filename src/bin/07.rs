use regex::Regex;
use std::collections::{BTreeMap, HashMap};
use std::fmt;
use std::ops::{Add, Div, Mul, Sub};

#[derive(Debug, Clone, Copy)]
enum Rule<'a> {
    At(i64, i64),
    Offset(i64, i64, &'a str),
    Between(&'a str, &'a str),
}

/// Keeps every line in order. Some names are defined more than once, and
/// part 2 needs all of those definitions, so this is a Vec, not a HashMap.
fn parse(input: &str) -> Vec<(&str, Rule<'_>)> {
    let re = Regex::new(concat!(
        r"^(?<name>\w+) is (?:",
        r"at (?<x>-?\d+),(?<y>-?\d+)",
        r"|(?<dx>[+-]\d+),(?<dy>[+-]\d+) from (?<from>\w+)",
        r"|between (?<a>\w+) and (?<b>\w+)",
        r")$",
    ))
    .unwrap();

    input
        .lines()
        .map(|l| {
            let c = re.captures(l).unwrap_or_else(|| panic!("bad line: {l}"));
            let s = |k| c.name(k).unwrap().as_str();
            let n = |k| s(k).parse::<i64>().unwrap();
            let rule = if c.name("x").is_some() {
                Rule::At(n("x"), n("y"))
            } else if c.name("dx").is_some() {
                Rule::Offset(n("dx"), n("dy"), s("from"))
            } else {
                Rule::Between(s("a"), s("b"))
            };
            (s("name"), rule)
        })
        .collect()
}

#[aoc::main(07)]
fn main(input: &str) -> (String, String) {
    let clues = parse(input);

    // Part 1: every name on SHOVEL's chain is defined, so follow it directly.
    let rules: HashMap<&str, Rule> = clues.iter().copied().collect();
    let (sx, sy) = find_rule(&rules, &rules["SHOVEL"]);

    // Part 2: X's chain uses names that are never defined (PSDP, FTDTQ), so
    // treat every clue as an equation and solve them all together.
    let [x, y] = solve(&clues, "X");

    (format!("{sx},{sy}"), format!("{x},{y}"))
}

fn find_rule(rules: &HashMap<&str, Rule<'_>>, rule: &Rule) -> (i64, i64) {
    match *rule {
        Rule::At(x, y) => (x, y),
        Rule::Offset(dx, dy, r) => {
            let (x, y) = find_rule(rules, &rules[r]);
            (x + dx, y + dy)
        }
        Rule::Between(r1, r2) => {
            let (x1, y1) = find_rule(rules, &rules[r1]);
            let (x2, y2) = find_rule(rules, &rules[r2]);
            ((x1 + x2) / 2, (y1 + y2) / 2)
        }
    }
}

/// Turns each clue into a linear equation over every name (x and y solved
/// together) and returns the only position of `target` that satisfies them all.
fn solve(clues: &[(&str, Rule)], target: &str) -> [Q; 2] {
    // Number every name, including ones that are only ever referenced.
    let mut id = HashMap::new();
    let mut equations = Vec::new();
    for &(name, rule) in clues {
        let n = var(&mut id, name);
        let (terms, rhs) = match rule {
            // n = (x, y)
            Rule::At(x, y) => (vec![(n, 1)], [x, y]),
            // n - r = (dx, dy)
            Rule::Offset(dx, dy, r) => (vec![(n, 1), (var(&mut id, r), -1)], [dx, dy]),
            // 2n - a - b = 0
            Rule::Between(a, b) => (
                vec![(n, 2), (var(&mut id, a), -1), (var(&mut id, b), -1)],
                [0, 0],
            ),
        };
        let mut row = BTreeMap::new();
        for (v, c) in terms {
            let e = row.entry(v).or_insert(Q::ZERO);
            *e = *e + Q::from(c);
        }
        row.retain(|_, c| *c != Q::ZERO);
        equations.push((row, rhs.map(Q::from)));
    }

    // Gaussian elimination. Each pivot row has a 1 in its own column and no
    // column of an older pivot.
    let mut pivots: Vec<(usize, BTreeMap<usize, Q>, [Q; 2])> = Vec::new();
    let mut pivot_of: HashMap<usize, usize> = HashMap::new();
    for (mut row, mut rhs) in equations {
        // Cancel existing pivots, oldest first. A pivot row only contains
        // newer pivots, so this always finishes.
        loop {
            let Some(i) = row.keys().filter_map(|c| pivot_of.get(c)).min().copied() else {
                break;
            };
            let (col, prow, prhs) = &pivots[i];
            let f = row[col];
            for (&c, &v) in prow {
                let e = row.entry(c).or_insert(Q::ZERO);
                *e = *e - f * v;
            }
            row.retain(|_, v| *v != Q::ZERO);
            rhs = [rhs[0] - f * prhs[0], rhs[1] - f * prhs[1]];
        }
        let Some((&col, &f)) = row.iter().next() else {
            assert!(rhs == [Q::ZERO; 2], "clues contradict each other");
            continue;
        };
        for v in row.values_mut() {
            *v = *v / f;
        }
        pivot_of.insert(col, pivots.len());
        pivots.push((col, row, rhs.map(|r| r / f)));
    }

    // Back-substitute, newest pivot first. Names no clue pins down get `free`;
    // the target only has an answer if it comes out the same whatever `free` is.
    let back = |free: i64| {
        let mut val = vec![[Q::from(free); 2]; id.len()];
        for (col, row, rhs) in pivots.iter().rev() {
            let mut v = *rhs;
            for (&c, &q) in row.iter().filter(|(c, _)| *c != col) {
                v = [v[0] - q * val[c][0], v[1] - q * val[c][1]];
            }
            val[*col] = v;
        }
        val
    };
    let t = id[target];
    let (a, b) = (back(0)[t], back(1)[t]);
    assert_eq!(a, b, "{target} is not pinned down by the clues");
    a
}

fn var<'a>(id: &mut HashMap<&'a str, usize>, name: &'a str) -> usize {
    let next = id.len();
    *id.entry(name).or_insert(next)
}

/// An exact fraction, kept in lowest terms with a positive denominator.
#[derive(Debug, Clone, Copy, PartialEq)]
struct Q(i128, i128);

impl Q {
    const ZERO: Q = Q(0, 1);

    fn new(n: i128, d: i128) -> Q {
        let g = gcd(n, d) * d.signum();
        Q(n / g, d / g)
    }
}

fn gcd(a: i128, b: i128) -> i128 {
    if b == 0 { a.abs() } else { gcd(b, a % b) }
}

impl From<i64> for Q {
    fn from(n: i64) -> Q {
        Q(n as i128, 1)
    }
}

impl Add for Q {
    type Output = Q;
    fn add(self, o: Q) -> Q {
        Q::new(self.0 * o.1 + o.0 * self.1, self.1 * o.1)
    }
}

impl Sub for Q {
    type Output = Q;
    fn sub(self, o: Q) -> Q {
        Q::new(self.0 * o.1 - o.0 * self.1, self.1 * o.1)
    }
}

impl Mul for Q {
    type Output = Q;
    fn mul(self, o: Q) -> Q {
        Q::new(self.0 * o.0, self.1 * o.1)
    }
}

impl Div for Q {
    type Output = Q;
    fn div(self, o: Q) -> Q {
        Q::new(self.0 * o.1, self.1 * o.0)
    }
}

impl fmt::Display for Q {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        if self.1 == 1 {
            write!(f, "{}", self.0)
        } else {
            write!(f, "{}/{}", self.0, self.1)
        }
    }
}
