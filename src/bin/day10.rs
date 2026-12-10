use itertools::iproduct;
use pathfinding::prelude::{astar, bfs};
use std::collections::HashMap;

type Region = Vec<Vec<u8>>;
type Cell = (usize, usize);

const DIRECTIONS: [(isize, isize); 4] = [(-1, 0), (1, 0), (0, -1), (0, 1)];

fn parse(input: &str) -> Vec<Region> {
    input
        .split("\n\n")
        .map(|region| region.lines().map(|line| line.bytes().collect()).collect())
        .collect()
}

fn cells(region: &Region) -> impl Iterator<Item = Cell> {
    iproduct!(0..region.len(), 0..region[0].len()).filter(move |&(r, c)| region[r][c] != b'#')
}

fn robots(region: &Region) -> Vec<Cell> {
    cells(region)
        .filter(|&(r, c)| region[r][c] == b'@')
        .collect()
}

fn step(region: &Region, (r, c): Cell, (dr, dc): (isize, isize)) -> Cell {
    let (nr, nc) = (r.wrapping_add_signed(dr), c.wrapping_add_signed(dc));
    if region[nr][nc] == b'#' {
        (r, c)
    } else {
        (nr, nc)
    }
}

fn distance_to_shelter(region: &Region, cell: Cell) -> usize {
    let path = bfs(
        &cell,
        |&cell| DIRECTIONS.map(|direction| step(region, cell, direction)),
        |&(r, c)| region[r][c] == b'S',
    );
    path.unwrap().len() - 1
}

fn one_at_a_time(region: &Region) -> usize {
    robots(region)
        .into_iter()
        .map(|robot| distance_to_shelter(region, robot))
        .sum()
}

fn broadcast(region: &Region) -> usize {
    let distance: HashMap<Cell, usize> = cells(region)
        .map(|cell| (cell, distance_to_shelter(region, cell)))
        .collect();
    let (_, instructions) = astar(
        &robots(region),
        |robots| {
            DIRECTIONS.map(|direction| {
                let moved = robots.iter().map(|&robot| step(region, robot, direction));
                (moved.collect(), 1)
            })
        },
        |robots| robots.iter().map(|robot| distance[robot]).max().unwrap(),
        |robots| robots.iter().all(|robot| distance[robot] == 0),
    )
    .unwrap();
    instructions
}

fn main() {
    let input = std::fs::read_to_string("inputs/day10.txt").unwrap();
    let regions = parse(&input);
    let part1: usize = regions.iter().map(one_at_a_time).product();
    let part2: usize = regions.iter().map(broadcast).product();
    println!("Part 1: {part1}");
    println!("Part 2: {part2}");
}
