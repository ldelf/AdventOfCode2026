fn parse(input: &str) -> Vec<i32> {
    input
        .trim()
        .chars()
        .map(|c| "rvbgyo".find(c).unwrap() as i32)
        .collect()
}

fn distance(program: &[i32]) -> i32 {
    std::iter::once(&0)
        .chain(program)
        .zip(program)
        .map(|(a, b)| 6 - (b - a).rem_euclid(6))
        .sum()
}

fn main() {
    let input = std::fs::read_to_string("inputs/day02.txt").unwrap();
    let program = parse(&input);
    let mut sorted = program.clone();
    sorted.sort_unstable();
    println!("Part 1: {}", distance(&program));
    println!("Part 2: {}", distance(&sorted));
}
