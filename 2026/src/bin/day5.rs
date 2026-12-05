use std::{collections::HashSet, fmt::Display};

#[derive(Debug)]
enum Op {
    Append(u32),
    Replace(String, String),
    Div(u32),
    Mul(u32),
    Oct,
    Bksp,
}

impl Op {
    fn parse(op: &str) -> Self {
        match op {
            "oct" => Op::Oct,
            "bksp" => Op::Bksp,
            _ if op.starts_with('/') => Op::Div(op[1..].parse().unwrap()),
            _ if op.starts_with('*') => Op::Mul(op[1..].parse().unwrap()),
            _ => match op.split_once("->") {
                Some((a, b)) => Op::Replace(a.to_string(), b.to_string()),
                None => Op::Append(op.parse().unwrap()),
            },
        }
    }

    fn apply(&self, v: u32) -> u32 {
        match self {
            Op::Append(a) => v * 10 + a,
            Op::Replace(a, b) => v.to_string().replace(a, b).parse().unwrap(),
            Op::Div(n) => v / n,
            Op::Mul(n) => v * n,
            Op::Oct => format!("{v:o}").parse().unwrap(),
            Op::Bksp => v / 10,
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
                found.insert(op1.apply(op2.apply(op3.apply(0))));
            }
        }
    }
    found.into_iter().sum::<u32>()
}

fn part2(input: &str) -> impl Display {
    let ops = input
        .split_ascii_whitespace()
        .map(|inst| Op::parse(inst.trim_matches(|c| c == '[' || c == ']')))
        .collect::<Vec<_>>();
    let mut queue = vec![0];
    let mut seen = HashSet::from([0]);
    while let Some(next) = queue.pop() {
        for op in ops.iter() {
            let res = op.apply(next);
            if res < 10_000 && seen.insert(res) {
                queue.push(res);
            }
        }
    }
    seen.into_iter().sum::<u32>()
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
