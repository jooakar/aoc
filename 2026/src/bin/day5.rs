use std::{collections::HashSet, fmt::Display};

#[derive(Debug)]
enum Op {
    Append(char),
    Replace(char, char),
    Div(u32),
    Mul(u32),
    Oct,
    Bksp,
}

impl Op {
    fn parse(op: &str) -> Self {
        match op.chars().collect::<Vec<_>>().as_slice() {
            [c] => Op::Append(*c),
            [a, '-', '>', b] => Op::Replace(*a, *b),
            ['/', tail @ ..] => Op::Div(tail.iter().collect::<String>().parse().unwrap()),
            ['*', tail @ ..] => Op::Mul(tail.iter().collect::<String>().parse().unwrap()),
            ['o', 'c', 't'] => Op::Oct,
            ['b', 'k', 's', 'p'] => Op::Bksp,
            _ => unreachable!(),
        }
    }

    fn apply(&self, v: &str) -> String {
        match self {
            Op::Append(c) => {
                if v == "0" {
                    format!("{c}")
                } else {
                    format!("{v}{c}")
                }
            }
            Op::Replace(a, b) => v.replace(*a, &b.to_string()),
            Op::Mul(n) => (v.parse::<u32>().unwrap_or(0) * n).to_string(),
            Op::Div(n) => (v.parse::<u32>().unwrap_or(0) / n).to_string(),
            Op::Oct => format!("{:o}", v.parse::<u32>().unwrap_or(0)),
            Op::Bksp => {
                if v.len() <= 1 {
                    "0".to_string()
                } else {
                    v[..v.len() - 1].to_string()
                }
            }
        }
    }
}

fn part1(input: &str) -> impl Display {
    let ops = input
        .split_ascii_whitespace()
        .map(|inst| Op::parse(inst.trim_matches(|c| c == '[' || c == ']')))
        .collect::<Vec<_>>();
    let mut found = HashSet::new();
    for op1 in ops.iter() {
        for op2 in ops.iter() {
            for op3 in ops.iter() {
                found.insert(op1.apply(&op2.apply(&op3.apply("0"))));
            }
        }
    }
    found
        .into_iter()
        .map(|n| n.parse::<u32>().unwrap())
        .sum::<u32>()
}

fn part2(input: &str) -> impl Display {
    let ops = input
        .split_ascii_whitespace()
        .map(|inst| Op::parse(inst.trim_matches(|c| c == '[' || c == ']')))
        .collect::<Vec<_>>();
    let mut queue = vec!["0".to_string()];
    let mut seen: HashSet<String> = HashSet::new();
    while let Some(next) = queue.pop() {
        for op in ops.iter() {
            let res = op.apply(&next);
            if !seen.contains(&res) && res.len() <= 4 {
                queue.push(res);
            }
        }
        seen.insert(next);
    }
    seen.into_iter()
        .map(|n| n.parse::<usize>().unwrap())
        .sum::<usize>()
}

fn main() {
    let arg: String = std::env::args().nth(1).unwrap_or("".to_string());
    if arg == "ex" {
        let example: &str = include_str!("../../input/5.ex");
        println!("EXAMPLE 1: {}", part1(example));
        println!("EXAMPLE 2: {}", part2(example));
    } else {
        let input: &str = include_str!("../../input/5");
        println!("PART 1: {}", part1(input));
        println!("PART 2: {}", part2(input));
    }
}
