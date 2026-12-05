use std::fmt::Display;

use aoc::util::{grid::Grid, point::Point};

fn part1(input: &str) -> impl Display {
    let grid = Grid::parse(input);
    let mut sum = 0;
    for x in 0..grid.width - 1 {
        for y in 0..grid.height - 1 {
            if grid[Point::new(x, y)] != b'#' {
                continue;
            }
            for i in 1..(grid.width - x).min(grid.height - y) {
                let all = [
                    Point::new(x, y + i),
                    Point::new(x + i, y),
                    Point::new(x + i, y + i),
                ]
                .into_iter()
                .all(|p| grid[p] == b'#');
                if all {
                    sum += 1;
                }
            }
        }
    }
    sum
}

fn part2(input: &str) -> impl Display {
    let grid = Grid::parse(input);
    let mut sum = 0;
    for x in 0..grid.width - 1 {
        for y in 0..grid.height - 1 {
            if grid[Point::new(x, y)] != b'#' {
                continue;
            }
            for i in 1..(grid.width - x).max(grid.height - y) {
                for j in 0..i {
                    let all = [
                        Point::new(x - j, y + i - j),
                        Point::new(x + i - j, y + j),
                        Point::new(x + i - 2 * j, y + i),
                    ]
                    .into_iter()
                    .all(|p| grid.contains(p) && grid[p] == b'#');
                    if all {
                        sum += 1;
                    }
                }
            }
        }
    }
    sum
}

fn main() {
    let arg: String = std::env::args().nth(1).unwrap_or("".to_string());
    if arg == "ex" {
        let example: &str = include_str!("../../input/3.ex");
        println!("EXAMPLE 1: {}", part1(example));
        println!("EXAMPLE 2: {}", part2(example));
    } else {
        let input: &str = include_str!("../../input/3");
        println!("PART 1: {}", part1(input));
        println!("PART 2: {}", part2(input));
    }
}
