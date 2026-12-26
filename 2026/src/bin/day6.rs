use std::{collections::HashMap, fmt::Display};

use aoc::util::{
    grid::Grid,
    nums::nums,
    point::{ORTHOGONAL, Point},
};

fn find_neighbors(input: &str) -> HashMap<u32, Vec<u32>> {
    let mut neighbors: HashMap<u32, Vec<u32>> = HashMap::new();
    input.lines().map(nums::<u32>).for_each(|ns| {
        ns.iter().skip(1).for_each(|&n| {
            neighbors.entry(n).or_default().push(ns[0]);
            neighbors.entry(ns[0]).or_default().push(n);
        });
    });
    neighbors
}

fn build_map(neighbors: &HashMap<u32, Vec<u32>>) -> Grid<u32> {
    let size = neighbors.len().isqrt() as i32;
    let mut map: Grid<u32> = Grid::new(size, size);
    for x in 0..size {
        for y in 0..size {
            let p = Point::new(x, y);
            let degree = 4 - ORTHOGONAL.iter().filter(|d| !map.contains(p - **d)).count();
            let existing: Vec<u32> = [Point::new(x, y - 1), Point::new(x - 1, y)]
                .into_iter()
                .filter(|&q| map.contains(q))
                .map(|q| map[q])
                .collect();
            let (&val, _) = neighbors
                .iter()
                .find(|(n, ns)| {
                    ns.len() == degree
                        && existing.iter().all(|a| ns.contains(a))
                        && !map.bytes.contains(n)
                })
                .unwrap();
            map[p] = val;
        }
    }
    map
}

fn part1(input: &str) -> impl Display {
    let neighbors = find_neighbors(input);
    let map = build_map(&neighbors);
    let size = neighbors.len().isqrt() as i32;
    map[Point::new(size / 2, size / 2)]
}

fn part2(input: &str) -> impl Display {
    let mut map = build_map(&find_neighbors(input));
    let targets = [Point::new(47, 30), Point::new(29, 59), Point::new(56, 35)];
    for _ in 0..2 {
        for _ in 0..4 {
            let [a, b, c] = [1, 2, 3].map(|n| map.find_point(n).unwrap());
            let offset = targets[0] - a;
            if b + offset == targets[1] && c + offset == targets[2] {
                let p = map.find_point(2026).unwrap() + offset;
                return p;
            }
            map = map.rotate_cw();
        }
        map = map.flip();
    }
    unreachable!()
}

fn main() {
    let arg: String = std::env::args().nth(1).unwrap_or("".to_string());
    if arg == "ex" {
        let example: &str = include_str!("../../input/6.ex");
        println!("EXAMPLE 1: {}", part1(example));
        println!("EXAMPLE 2: {}", part2(example));
    } else {
        let input: &str = include_str!("../../input/6");
        println!("PART 1: {}", part1(input));
        println!("PART 2: {}", part2(input));
    }
}
