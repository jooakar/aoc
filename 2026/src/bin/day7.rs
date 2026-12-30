use std::{collections::HashMap, fmt::Display};

use aoc::util::point::Point;
use regex::Regex;
use z3::{Solver, ast::Real};

#[derive(Debug)]
enum Op {
    At(Point),
    From(String, Point),
    Between(String, String),
}

fn find_pos(target: &str, ops: &HashMap<String, Op>) -> Point {
    match &ops[target] {
        Op::At(p) => *p,
        Op::From(t, p) => find_pos(t, ops) + *p,
        Op::Between(a, b) => (find_pos(a, ops) + find_pos(b, ops)) / 2,
    }
}

fn parse_ops(input: &str) -> Vec<(String, Op)> {
    let at = Regex::new(r"([A-Z]+) is at (\d+),(\d+)").unwrap();
    let from = Regex::new(r"([A-Z]+) is ([+-]\d+),([+-]\d+) from ([A-Z]+)").unwrap();
    let between = Regex::new(r"([A-Z]+) is between ([A-Z]+) and ([A-Z]+)").unwrap();
    let pt = |x: &str, y: &str| Point::new(x.parse().unwrap(), y.parse().unwrap());

    input
        .lines()
        .map(|l| {
            if let Some((_, [n, x, y])) = at.captures(l).map(|c| c.extract()) {
                (n.into(), Op::At(pt(x, y)))
            } else if let Some((_, [n, x, y, f])) = from.captures(l).map(|c| c.extract()) {
                (n.into(), Op::From(f.into(), pt(x, y)))
            } else if let Some((_, [n, a, b])) = between.captures(l).map(|c| c.extract()) {
                (n.into(), Op::Between(a.into(), b.into()))
            } else {
                unreachable!()
            }
        })
        .collect()
}

fn part1(input: &str) -> impl Display {
    find_pos("SHOVEL", &parse_ops(input).into_iter().collect())
}

fn part2(input: &str) -> impl Display {
    let var = |n: &str| {
        (
            Real::new_const(format!("{n}.x")),
            Real::new_const(format!("{n}.y")),
        )
    };
    let num = |v: i32| Real::from_rational(v.into(), 1);
    let solver = Solver::new();
    for (id, op) in parse_ops(input) {
        let (x, y) = var(&id);
        let (ex, ey) = match op {
            Op::At(p) => (num(p.x), num(p.y)),
            Op::From(f, p) => {
                let (fx, fy) = var(&f);
                (fx + num(p.x), fy + num(p.y))
            }
            Op::Between(a, b) => {
                let ((ax, ay), (bx, by)) = (var(&a), var(&b));
                ((ax + bx) / num(2), (ay + by) / num(2))
            }
        };
        solver.assert(x.eq(ex));
        solver.assert(y.eq(ey));
    }
    solver.check();
    let model = solver.get_model().unwrap();
    let (x, y) = var("X");
    format!(
        "{},{}",
        model.eval(&x, true).unwrap().approx(1),
        model.eval(&y, true).unwrap().approx(1)
    )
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
