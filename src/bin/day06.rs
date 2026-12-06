use itertools::{Itertools, iproduct};
use petgraph::algo::dijkstra;
use petgraph::graphmap::UnGraphMap;
use std::collections::HashMap;

fn parse(input: &str) -> UnGraphMap<&str, ()> {
    UnGraphMap::from_edges(input.lines().flat_map(|line| {
        let (light, others) = line.split_once('-').unwrap();
        others.split(',').map(move |other| (light, other))
    }))
}

fn corner_distances<'a>(wires: &UnGraphMap<&'a str, ()>) -> Vec<HashMap<&'a str, i32>> {
    wires
        .nodes()
        .filter(|&light| wires.neighbors(light).count() == 2)
        .map(|corner| dijkstra(wires, corner, None, |_| 1).into_iter().collect())
        .collect()
}

fn coordinate(corners: &[HashMap<&str, i32>], anchors: [(&str, i32); 3], light: &str) -> i32 {
    iproduct!(corners, corners)
        .find_map(|(a, b)| {
            let axis = |light: &str| (a[light] - b[light]) / 2;
            let shifts = anchors.map(|(anchor, x)| x - axis(anchor));
            shifts.iter().all_equal().then_some(axis(light) + shifts[0])
        })
        .unwrap()
}

fn main() {
    let input = std::fs::read_to_string("inputs/day06.txt").unwrap();
    let wires = parse(&input);
    let corners = corner_distances(&wires);
    let center = wires
        .nodes()
        .find(|light| corners.iter().map(|corner| corner[light]).all_equal())
        .unwrap();
    let x = coordinate(&corners, [("1", 47), ("2", 29), ("3", 56)], "2026");
    let y = coordinate(&corners, [("1", 30), ("2", 59), ("3", 35)], "2026");
    println!("Part 1: {center}");
    println!("Part 2: {x},{y}");
}
