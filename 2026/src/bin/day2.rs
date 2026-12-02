use std::fmt::Display;

use itertools::Itertools;

fn part1(input: &str) -> impl Display {
    let mut pattern = "oygbvr".chars().cycle();
    input
        .chars()
        .map(|c| pattern.by_ref().take_while(|&p| p != c).count() + 1)
        .sum::<usize>()
}

fn part2(input: &str) -> impl Display {
    let mut counts = input.chars().counts();
    let mut sum = 0;
    let mut curr = 'r';
    while !counts.is_empty() {
        let c = "roygbvroygbv"
            .chars()
            .skip_while(|&ch| ch != curr)
            .skip(1)
            .take(6)
            .zip(1..=6)
            .filter(|(c, _)| counts.contains_key(c))
            .last()
            .unwrap();
        sum += c.1 + 6 * (counts[&c.0] - 1);
        curr = c.0;
        counts.remove(&c.0);
    }
    sum
}

fn main() {
    let arg: String = std::env::args().nth(1).unwrap_or("".to_string());
    if arg == "ex" {
        let example: &str = include_str!("../../input/2.ex").trim();
        println!("EXAMPLE 1: {}", part1(example));
        println!("EXAMPLE 2: {}", part2(example));
    } else {
        let input: &str = include_str!("../../input/2").trim();
        println!("PART 1: {}", part1(input));
        println!("PART 2: {}", part2(input));
    }
}
