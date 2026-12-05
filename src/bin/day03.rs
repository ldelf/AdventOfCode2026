use itertools::Itertools;

fn parse(input: &str) -> Vec<Vec<bool>> {
    input
        .lines()
        .map(|line| line.chars().map(|c| c == '#').collect())
        .collect()
}

fn squares(grid: &[Vec<bool>], rotated: bool) -> usize {
    let tree = |r: isize, c: isize| {
        grid.get(r as usize)
            .and_then(|row| row.get(c as usize))
            .copied()
            .unwrap_or(false)
    };
    let trees: Vec<(isize, isize)> = grid
        .iter()
        .enumerate()
        .flat_map(|(r, row)| {
            row.iter()
                .enumerate()
                .filter(|&(_, &t)| t)
                .map(move |(c, _)| (r as isize, c as isize))
        })
        .collect();
    trees
        .iter()
        .array_combinations()
        .filter(|&[&(r1, c1), &(r2, c2)]| {
            let (dr, dc) = (r2 - r1, c2 - c1);
            dc > 0 && (dr == 0 || rotated) && tree(r1 + dc, c1 - dr) && tree(r2 + dc, c2 - dr)
        })
        .count()
}

fn main() {
    let input = std::fs::read_to_string("inputs/day03.txt").unwrap();
    let grid = parse(&input);
    println!("Part 1: {}", squares(&grid, false));
    println!("Part 2: {}", squares(&grid, true));
}
