use itertools::Itertools;

fn by_frequency(input: &str) -> Vec<(u64, usize)> {
    input
        .lines()
        .map(|line| line.parse().unwrap())
        .counts()
        .into_iter()
        .sorted_unstable_by_key(|&(_, c)| c)
        .collect()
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
