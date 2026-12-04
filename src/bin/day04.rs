fn instructions(barcode: &str) -> usize {
    let colors = barcode.as_bytes();
    (1..=colors.len())
        .find(|&p| {
            (0..p).all(|r| {
                let mut known = colors[r..].iter().step_by(p).filter(|&&c| c != b'?');
                let first = known.next();
                known.all(|c| Some(c) == first)
            })
        })
        .unwrap()
}

fn main() {
    let input = std::fs::read_to_string("inputs/day04.txt").unwrap();
    let barcode: String = input.lines().collect();
    println!("Part 1: {}", input.lines().map(instructions).sum::<usize>());
    println!("Part 2: {}", instructions(&barcode));
}
