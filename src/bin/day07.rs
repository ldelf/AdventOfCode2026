use std::collections::HashMap;

type Equation<'a> = (HashMap<&'a str, f64>, f64);

fn parse(input: &str, axis: usize) -> Vec<Equation<'_>> {
    let coord = |pair: &str| -> f64 { pair.split(',').nth(axis).unwrap().parse().unwrap() };
    input
        .lines()
        .map(|line| {
            let (name, place) = line.split_once(" is ").unwrap();
            if let Some(at) = place.strip_prefix("at ") {
                (HashMap::from([(name, 1.0)]), coord(at))
            } else if let Some(between) = place.strip_prefix("between ") {
                let (a, b) = between.split_once(" and ").unwrap();
                (HashMap::from([(name, 1.0), (a, -0.5), (b, -0.5)]), 0.0)
            } else {
                let (offset, other) = place.split_once(" from ").unwrap();
                (HashMap::from([(name, 1.0), (other, -1.0)]), coord(offset))
            }
        })
        .collect()
}

fn solve(mut equations: Vec<Equation<'_>>) -> HashMap<&str, i64> {
    for i in 0..equations.len() {
        let (mut terms, mut value) = std::mem::take(&mut equations[i]);
        let Some((&name, &pivot)) = terms.iter().next() else {
            continue;
        };
        terms.values_mut().for_each(|c| *c /= pivot);
        value /= pivot;
        for (other_terms, other_value) in &mut equations {
            if let Some(&times) = other_terms.get(name) {
                for (&term, c) in &terms {
                    *other_terms.entry(term).or_default() -= times * c;
                }
                other_terms.retain(|_, c| c.abs() > 1e-9);
                *other_value -= times * value;
            }
        }
        equations[i] = (terms, value);
    }
    equations
        .into_iter()
        .filter(|(terms, _)| terms.len() == 1)
        .map(|(terms, value)| (*terms.keys().next().unwrap(), value.round() as i64))
        .collect()
}

fn main() {
    let input = std::fs::read_to_string("inputs/day07.txt").unwrap();
    let x = solve(parse(&input, 0));
    let y = solve(parse(&input, 1));
    println!("Part 1: {},{}", x["SHOVEL"], y["SHOVEL"]);
    println!("Part 2: {},{}", x["X"], y["X"]);
}
