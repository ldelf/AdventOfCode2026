use std::cmp::Ordering::{self, Greater, Less};

type Instruction = (bool, i64, Option<(Ordering, i64)>);
type Steps = Vec<(i64, i64)>;

const INF: i64 = 1 << 60;

fn parse(input: &str) -> Vec<Instruction> {
    input
        .lines()
        .map(|line| {
            let w: Vec<_> = line.split(' ').collect();
            let n = |s: &str| s.parse::<i64>().unwrap();
            let cond = match w[5..] {
                [.., "<", y] => Some((Less, n(y))),
                [.., ">", y] => Some((Greater, n(y))),
                _ => None,
            };
            let add = w[2] == "acc";
            (add, n(w[if add { 4 } else { 2 }]), cond)
        })
        .collect()
}

fn run(program: &[Instruction], mut acc: i64) -> i64 {
    for &(add, x, cond) in program {
        acc = match cond {
            Some((order, y)) if acc.cmp(&y) != order => acc,
            _ if add => acc + x,
            _ => x - acc,
        };
    }
    acc
}

fn split(steps: Steps, at: i64) -> (Steps, Steps) {
    let left: i64 = steps.iter().filter(|s| s.0 < at).map(|s| s.1).sum();
    let (mut below, mut above): (Steps, Steps) = steps.into_iter().partition(|s| s.0 < at);
    below.push((at, -left));
    above.push((at, left));
    (below, above)
}

fn solve(program: &[Instruction], item: i64) -> i64 {
    let mut steps = vec![(-INF, 1), (INF, -1)];
    for &(add, x, cond) in program {
        let (mut kept, moved) = match cond {
            Some((Less, y)) => {
                let (below, above) = split(steps, y);
                (above, below)
            }
            Some((_, y)) => split(steps, y + 1),
            None => (vec![], steps),
        };
        for (p, d) in moved {
            kept.push(if add { (p + x, d) } else { (x + 1 - p, -d) });
        }
        steps = kept;
    }
    steps.iter().filter(|s| s.0 <= item).map(|s| s.1).sum()
}

fn main() {
    let input = std::fs::read_to_string("inputs/day11.txt").unwrap();
    let program = parse(&input);
    println!("Part 1: {}", run(&program, 2026));
    println!("Part 2: {}", solve(&program, 2026));
}
