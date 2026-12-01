use std::collections::HashMap;

fn by_frequency(input: &str) -> Vec<(u64, usize)> {
    let mut counts: HashMap<u64, usize> = HashMap::new();
    for line in input.lines() {
        *counts.entry(line.parse().unwrap()).or_default() += 1;
    }
    let mut by_freq: Vec<_> = counts.into_iter().collect();
    by_freq.sort_unstable_by_key(|&(_, c)| c);
    by_freq
}

fn product(ids: &[(u64, usize)]) -> u64 {
    ids.iter().map(|&(id, _)| id).product()
}

fn main() {
    let input = std::fs::read_to_string("inputs/day01.txt").unwrap();
    let by_freq = by_frequency(&input);
    println!("Part 1: {}", product(&by_freq[by_freq.len() - 3..]));
    println!("Part 2: {}", product(&by_freq[..3]));
}
