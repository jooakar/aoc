use std::fmt::Display;

use regex::bytes::Regex;

fn part1(input: &str) -> impl Display {
    parse_input(input)
        .iter()
        .filter(|instruction| {
            let mut grid = vec![vec![false; instruction.width]; instruction.height];
            true
        })
        .count()
}

fn part2(input: &str) -> impl Display {
    1234
}

fn parse_input(input: &str) -> Vec<Instruction> {
    let elems: Vec<_> = input.split("\n\n").collect();
    let presents: Vec<_> = elems
        .iter()
        .take(elems.len() - 1)
        .map(|e| Present::new(e))
        .collect();
    let re = Regex::new(r"(\d+)x(\d+): (.*)").unwrap();
    elems
        .iter()
        .last()
        .unwrap()
        .lines()
        .map(|l| {
            let (_, [w, h, amounts]) = re.captures(l.as_bytes()).unwrap().extract();
            let to_num = |i| std::str::from_utf8(i).unwrap().parse().unwrap();
            let mut instruction = Instruction {
                width: to_num(w),
                height: to_num(h),
                presents: vec![],
            };
            for (i, n) in amounts.split(|&c| c == b' ').enumerate() {
                let n = to_num(n);
                if n > 0 {
                    instruction.presents.push((presents[i], n));
                }
            }
            instruction
        })
        .collect()
}

#[derive(Debug)]
struct Instruction {
    width: usize,
    height: usize,
    presents: Vec<(Present, usize)>,
}

#[derive(Clone, Copy, Debug)]
struct Present {
    cells: [[bool; 3]; 3],
}

impl Present {
    fn new(pattern: &str) -> Self {
        let mut cells = [[false; 3]; 3];
        let (_, present) = pattern.split_once(":\n").unwrap();
        dbg!(present);
        for (row, line) in present.lines().enumerate() {
            for (col, char) in line.chars().enumerate() {
                cells[row][col] = char == '#';
            }
        }
        Present { cells }
    }

    fn rotate(&self) -> Self {
        let mut cells = [[false; 3]; 3];
        for row in 0..3 {
            for col in 0..3 {
                cells[col][2 - row] = self.cells[row][col];
            }
        }
        Present { cells }
    }

    fn flip(&self) -> Self {
        let mut cells = [[false; 3]; 3];
        for row in 0..3 {
            for col in 0..3 {
                cells[2 - row][col] = self.cells[row][col];
            }
        }
        Present { cells }
    }
}

fn main() {
    let arg: String = std::env::args().nth(1).unwrap_or("".to_string());
    if arg == "ex" {
        let example: &str = include_str!("../../input/12.ex");
        println!("EXAMPLE 1: {}", part1(example));
        println!("EXAMPLE 2: {}", part2(example));
    } else {
        let input: &str = include_str!("../../input/12");
        println!("PART 1: {}", part1(input));
        println!("PART 2: {}", part2(input));
    }
}
