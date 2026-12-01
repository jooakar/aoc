use std::{collections::HashMap, fmt::Display};

use aoc::util::nums::nums;

fn part1(input: &str) -> impl Display {
    let mut counts: HashMap<u32, u32> = HashMap::new();
    nums::<u32>(input).into_iter().for_each(|n| {
        counts.entry(n).and_modify(|num| *num += 1).or_insert(1);
    });
    let mut v: Vec<_> = counts.iter().collect();
    v.sort_by(|a, b| b.1.cmp(&a.1));
    v.iter().take(3).fold(1, |acc, e| acc * e.0)
}

fn part2(input: &str) -> impl Display {
    let mut counts: HashMap<u32, u32> = HashMap::new();
    nums::<u32>(input).into_iter().for_each(|n| {
        counts.entry(n).and_modify(|num| *num += 1).or_insert(1);
    });
    let mut v: Vec<_> = counts.iter().collect();
    v.sort_by(|a, b| a.1.cmp(&b.1));
    v.iter().take(3).fold(1, |acc, e| acc * e.0)
}

fn main() {
    let arg: String = std::env::args().nth(1).unwrap_or("".to_string());
    if arg == "ex" {
        let example: &str = include_str!("../../input/1.ex");
        println!("EXAMPLE 1: {}", part1(example));
        println!("EXAMPLE 2: {}", part2(example));
    } else {
        let input: &str = include_str!("../../input/1");
        println!("PART 1: {}", part1(input));
        println!("PART 2: {}", part2(input));
    }
}
