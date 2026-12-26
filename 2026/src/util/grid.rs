use crate::util::point::*;

use core::str;
use std::{
    fmt::Display,
    ops::{Index, IndexMut},
};

#[derive(Clone, PartialEq, Eq, Hash)]
pub struct Grid<T> {
    pub width: i32,
    pub height: i32,
    pub bytes: Vec<T>,
}

impl Grid<u8> {
    pub fn parse(input: &str) -> Self {
        let data: Vec<_> = input.lines().map(str::as_bytes).collect();
        let width = data[0].len();
        let height = data.len();
        let mut bytes = Vec::with_capacity(width * height);
        data.iter().for_each(|line| bytes.extend_from_slice(line));
        Grid {
            width: width as i32,
            height: height as i32,
            bytes,
        }
    }

    pub fn print_chars(&self) {
        for y in 0..self.height {
            for x in 0..self.width {
                let point = Point::new(x, y);
                print!("{}", self[point] as char);
            }
            println!();
        }
        println!();
    }
}

impl<T: Display> Grid<T> {
    pub fn print(&self) {
        for y in 0..self.height {
            for x in 0..self.width {
                let point = Point::new(x, y);
                print!(" {} ", self[point]);
            }
            println!();
        }
        println!();
    }
}

impl<T: Default + Clone> Grid<T> {
    #[inline]
    pub fn new(width: i32, height: i32) -> Self {
        Grid {
            width,
            height,
            bytes: vec![T::default(); (width * height) as usize],
        }
    }
}

impl<T: Clone> Grid<T> {
    pub fn rotate_cw(&self) -> Self {
        let bytes = (0..self.width)
            .flat_map(|y| (0..self.height).map(move |x| Point::new(y, self.height - 1 - x)))
            .map(|p| self[p].clone())
            .collect();
        Grid {
            width: self.height,
            height: self.width,
            bytes,
        }
    }

    pub fn flip(&self) -> Self {
        let bytes = (0..self.height)
            .flat_map(|y| (0..self.width).rev().map(move |x| Point::new(x, y)))
            .map(|p| self[p].clone())
            .collect();
        Grid {
            width: self.width,
            height: self.height,
            bytes,
        }
    }
}

impl<T> Grid<T> {
    #[inline]
    pub fn contains(&self, point: Point) -> bool {
        point.x >= 0 && point.y >= 0 && point.x < self.width && point.y < self.height
    }
}

impl<T: PartialEq> Grid<T> {
    pub fn find_point(&self, item: T) -> Option<Point> {
        for x in 0..self.width {
            for y in 0..self.height {
                let p = Point::new(x, y);
                if self[p] == item {
                    return Some(p);
                }
            }
        }
        None
    }
}

impl<T> Index<Point> for Grid<T> {
    type Output = T;

    #[inline]
    fn index(&self, index: Point) -> &Self::Output {
        &self.bytes[(index.x + index.y * self.width) as usize]
    }
}

impl<T> IndexMut<Point> for Grid<T> {
    fn index_mut(&mut self, index: Point) -> &mut Self::Output {
        &mut self.bytes[(index.x + index.y * self.width) as usize]
    }
}
