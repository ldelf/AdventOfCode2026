use itertools::Itertools;
use std::collections::HashSet;

fn parse(input: &str) -> Vec<&str> {
    input
        .split_whitespace()
        .map(|button| button.trim_matches(['[', ']']))
        .collect()
}

fn press(value: u64, button: &str) -> u64 {
    let num = |s: &str| s.parse::<u64>().unwrap();
    let next = if let Some(a) = button.strip_prefix('*') {
        value * num(a)
    } else if let Some(a) = button.strip_prefix('/') {
        value / num(a)
    } else if let Some((a, b)) = button.split_once("->") {
        num(&value.to_string().replace(a, b))
    } else if button == "oct" {
        num(&format!("{value:o}"))
    } else if button == "bksp" {
        value / 10
    } else {
        num(&format!("{value}{button}"))
    };
    if next < 10_000 { next } else { value }
}

fn by_presses(buttons: &[&str]) -> Vec<Vec<u64>> {
    let mut seen = HashSet::from([0]);
    std::iter::successors(Some(vec![0]), |level| {
        let next: Vec<_> = level
            .iter()
            .cartesian_product(buttons)
            .map(|(&value, button)| press(value, button))
            .filter(|&value| seen.insert(value))
            .collect();
        (!next.is_empty()).then_some(next)
    })
    .collect()
}

fn main() {
    let input = std::fs::read_to_string("inputs/day05.txt").unwrap();
    let reached = by_presses(&parse(&input));
    println!("Part 1: {}", reached[..=3].iter().flatten().sum::<u64>());
    println!("Part 2: {}", reached.iter().flatten().sum::<u64>());
}
