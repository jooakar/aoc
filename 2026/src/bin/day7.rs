use std::{
    collections::{HashMap, HashSet},
    fmt::Display,
};

use aoc::util::point::Point;
use regex::Regex;

#[derive(Debug)]
enum Op {
    At(Point),
    From(String, Point),
    Between(String, String),
    Endpoint(String, String),
}

fn find_pos(
    target: &str,
    ops: &HashMap<String, Vec<Op>>,
    seen: &mut HashSet<String>,
) -> Option<Point> {
    if !seen.insert(target.to_string()) {
        return None;
    }
    let res = ops.get(target)?.iter().find_map(|op| match op {
        Op::At(p) => Some(*p),
        Op::From(t, p) => find_pos(t, ops, seen).map(|q| q + *p),
        Op::Between(a, b) => Some((find_pos(a, ops, seen)? + find_pos(b, ops, seen)?) / 2),
        Op::Endpoint(a, b) => Some(find_pos(b, ops, seen)? * 2 - find_pos(a, ops, seen)?),
    });
    seen.remove(target);
    res
}

fn parse_ops(input: &str) -> HashMap<String, Vec<Op>> {
    let at = Regex::new(r"([A-Z]+) is at (\d+),(\d+)").unwrap();
    let from = Regex::new(r"([A-Z]+) is ([+-]\d+),([+-]\d+) from ([A-Z]+)").unwrap();
    let between = Regex::new(r"([A-Z]+) is between ([A-Z]+) and ([A-Z]+)").unwrap();

    let mut ops: HashMap<String, Vec<Op>> = HashMap::new();
    let mut add = |name: &str, op| ops.entry(name.into()).or_default().push(op);
    let pt = |x: &str, y: &str| Point::new(x.parse().unwrap(), y.parse().unwrap());
    input.lines().for_each(|op| {
        if let Some((_, [name, px, py])) = at.captures(op).map(|c| c.extract()) {
            add(name, Op::At(pt(px, py)));
        } else if let Some((_, [name, px, py, from])) = from.captures(op).map(|c| c.extract()) {
            let p = pt(px, py);
            add(name, Op::From(from.into(), p));
            add(from, Op::From(name.into(), -p));
        } else if let Some((_, [name, a, b])) = between.captures(op).map(|c| c.extract()) {
            add(name, Op::Between(a.into(), b.into()));
            add(a, Op::Endpoint(b.into(), name.into()));
            add(b, Op::Endpoint(a.into(), name.into()));
        } else {
            unreachable!()
        }
    });
    ops
}

fn part1(input: &str) -> impl Display {
    find_pos("SHOVEL", &parse_ops(input), &mut HashSet::new()).unwrap()
}

fn part2(input: &str) -> impl Display {
    // broken piece of shit, won't solve with my simpleton setup
    find_pos("X", &parse_ops(input), &mut HashSet::new()).unwrap()
}

fn main() {
    let arg: String = std::env::args().nth(1).unwrap_or("".to_string());
    if arg == "ex" {
        let example: &str = include_str!("../../input/7.ex");
        println!("EXAMPLE 1: {}", part1(example));
        println!("EXAMPLE 2: {}", part2(example));
    } else {
        let input: &str = include_str!("../../input/7");
        println!("PART 1: {}", part1(input));
        println!("PART 2: {}", part2(input));
    }
}
