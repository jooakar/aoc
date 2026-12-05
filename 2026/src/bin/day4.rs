use std::fmt::Display;

fn min_seq(input: Vec<char>) -> usize {
    (1..=input.len())
        .into_iter()
        .find(|&le| {
            let mut block = vec!['?'; le];
            for (i, &c) in input.iter().enumerate() {
                match (block[i % le], c) {
                    ('?', _) => block[i % le] = c,
                    (_, '?') => {}
                    (b, c) if b != c => return false,
                    _ => {}
                }
            }
            true
        })
        .unwrap()
}

fn part1(input: &str) -> impl Display {
    input
        .lines()
        .map(|line| line.chars().collect::<Vec<_>>())
        .map(|line| min_seq(line))
        .sum::<usize>()
}

fn part2(input: &str) -> impl Display {
    let input: Vec<_> = input.chars().filter(|c| !c.is_whitespace()).collect();
    min_seq(input)
}

fn main() {
    let arg: String = std::env::args().nth(1).unwrap_or("".to_string());
    if arg == "ex" {
        let example: &str = include_str!("../../input/4.ex");
        println!("EXAMPLE 1: {}", part1(example));
        println!("EXAMPLE 2: {}", part2(example));
    } else {
        let input: &str = include_str!("../../input/4");
        println!("PART 1: {}", part1(input));
        println!("PART 2: {}", part2(input));
    }
}
