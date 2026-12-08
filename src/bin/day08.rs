use itertools::Itertools;

fn parse(input: &str) -> (&str, usize, usize) {
    let (seed, start, length) = input
        .lines()
        .map(|line| line.split_once(": ").unwrap().1)
        .collect_tuple()
        .unwrap();
    (seed, start.parse().unwrap(), length.parse().unwrap())
}

fn letter(seed: &[u8], mut position: usize) -> u8 {
    if position < seed.len() {
        return seed[position];
    }
    position -= seed.len();
    let mut step = 1;
    while position >= step {
        position -= step;
        step += 1;
    }
    letter(seed, 2 * step - 2 - position)
}

fn password(seed: &str, start: usize, length: usize) -> String {
    (start - 1..start - 1 + length)
        .map(|position| letter(seed.as_bytes(), position) as char)
        .collect()
}

fn main() {
    let input = std::fs::read_to_string("inputs/day08.txt").unwrap();
    let (seed, start, length) = parse(&input);
    let real_start = start + 100_000_000_000_000;
    println!("Part 1: {}", password(seed, start, length));
    println!("Part 2: {}", password(seed, real_start, length));
}
