use itertools::Itertools;

fn parse_list(s: &str) -> Vec<usize> {
    s[1..s.len() - 1]
        .split(',')
        .map(|n| n.parse().unwrap())
        .collect_vec()
}

fn solve_p1(buttons: &[Vec<usize>], lights: &str) -> usize {
    let target = lights
        .chars()
        .enumerate()
        .fold(0usize, |mask, (i, c)| {
            if c == '#' { mask | (1 << i) } else { mask }
        });

    let button_masks = buttons
        .iter()
        .map(|button| button.iter().fold(0usize, |mask, &i| mask | (1 << i)))
        .collect_vec();

    let mut best = usize::MAX;

    for subset in 0..(1 << button_masks.len()) {
        let mut state = 0;
        let mut presses = 0;

        for (i, &button) in button_masks.iter().enumerate() {
            if subset & (1 << i) != 0 {
                state ^= button;
                presses += 1;
            }
        }

        if state == target {
            best = best.min(presses);
        }
    }

    best
}

fn solve_p2(buttons: &[Vec<usize>], jolts: &[usize]) -> usize {
    use good_lp::*;

    let mut vars = variables!();
    let press_vars = (0..buttons.len())
        .map(|_| vars.add(variable().integer().min(0)))
        .collect_vec();

    let objective = press_vars.iter().sum::<Expression>();
    let mut problem = vars.minimise(objective.clone()).using(default_solver);

    let mut counter_exprs = vec![0.into_expression(); jolts.len()];
    for (button_i, button) in buttons.iter().enumerate() {
        for &counter in button {
            counter_exprs[counter] += press_vars[button_i];
        }
    }

    for (expr, &target) in counter_exprs.into_iter().zip(jolts) {
        problem = problem.with(expr.eq(target as f64));
    }

    let solution = problem.solve().unwrap();
    solution.eval(&objective).round() as usize
}

#[aoc::main(10)]
fn main(input: &str) -> (usize, usize) {
    let machines = input
        .lines()
        .map(|line| {
            let (lights_str, rest) = line.split_once(' ').unwrap();
            let (buttons_str, jolts_str) = rest.rsplit_once(' ').unwrap();

            let lights = lights_str[1..lights_str.len() - 1].to_string();
            let buttons = buttons_str.split(' ').map(parse_list).collect_vec();
            let jolts = parse_list(jolts_str);

            (lights, buttons, jolts)
        })
        .collect_vec();

    let p1 = machines
        .iter()
        .map(|(lights, buttons, _)| solve_p1(buttons, lights))
        .sum();
    let p2 = machines
        .iter()
        .map(|(_, buttons, jolts)| solve_p2(buttons, jolts))
        .sum();

    (p1, p2)
}
