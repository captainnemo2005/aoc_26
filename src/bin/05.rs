use std::collections::HashSet;

#[aoc::main(05)]
fn main(input: &str) -> (usize, usize) {
    let buttons = parse_input(input);

    let p1 = reachable(&buttons, 3, u64::MAX).iter().sum::<u64>() as usize;
    let p2 = reachable(&buttons, usize::MAX, 9999).iter().sum::<u64>() as usize;
    (p1, p2)
}

/// Every value reachable from 0 in at most `max_presses` presses,
/// where a press that would push the display above `max_value` does nothing.
fn reachable(buttons: &[Button], max_presses: usize, max_value: u64) -> HashSet<u64> {
    let mut seen = HashSet::from([0]);
    let mut frontier = vec![0];
    for _ in 0..max_presses {
        if frontier.is_empty() {
            break; // nothing new reachable, so we're done
        }
        let mut next = Vec::new();
        for &value in &frontier {
            for button in buttons {
                let new_value = apply(value, button, max_value);
                if seen.insert(new_value) {
                    next.push(new_value);
                }
            }
        }
        frontier = next;
    }
    seen
}

fn apply(value: u64, button: &Button, max_value: u64) -> u64 {
    let result = match *button {
        Button::Number(n) => format!("{value}{n}").parse().ok(),
        Button::Multiply(n) => value.checked_mul(n),
        Button::Divide(n) => Some(value / n),
        Button::Replace(a, b) => value
            .to_string()
            .replace(&a.to_string(), &b.to_string())
            .parse()
            .ok(),
        Button::Oct => Some(oct(value)),
        Button::BackSpace => Some(value / 10),
    };
    // A press that would exceed the screen limit does nothing.
    result.filter(|&v| v <= max_value).unwrap_or(value)
}

fn parse_input(input: &str) -> Vec<Button> {
    input.split_whitespace().map(parse_button).collect()
}

fn parse_button(token: &str) -> Button {
    let inner = token
        .strip_prefix('[')
        .and_then(|t| t.strip_suffix(']'))
        .unwrap_or_else(|| panic!("button not in brackets: {token}"));

    if inner == "oct" {
        Button::Oct
    } else if inner == "bksp" {
        Button::BackSpace
    } else if let Some(n) = inner.strip_prefix('*') {
        Button::Multiply(n.parse().unwrap())
    } else if let Some(n) = inner.strip_prefix('/') {
        Button::Divide(n.parse().unwrap())
    } else if let Some((from, to)) = inner.split_once("->") {
        Button::Replace(from.parse().unwrap(), to.parse().unwrap())
    } else {
        Button::Number(inner.parse().unwrap())
    }
}
#[derive(Debug)]
enum Button {
    Number(u64),
    Multiply(u64),
    Divide(u64),
    Replace(u64, u64),
    Oct,
    BackSpace,
}

fn oct(mut n: u64) -> u64 {
    let (mut result, mut place) = (0, 1);
    while n > 0 {
        result += (n % 8) * place;
        n /= 8;
        place *= 10;
    }
    result
}
