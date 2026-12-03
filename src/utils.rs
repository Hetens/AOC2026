// stuff I use a lot, every day does `use crate::utils::*;`
#![allow(dead_code, unused_imports)]

pub use std::cmp::{max, min, Ordering, Reverse};
pub use std::collections::{BTreeMap, BTreeSet, BinaryHeap, HashMap, HashSet, VecDeque};
pub use std::fmt::Display;

// all the numbers in a string, "x=-3, y=14" -> [-3, 14]
pub fn ints(s: &str) -> Vec<i64> {
    let mut nums = Vec::new();
    let mut current = String::new();

    for ch in s.chars().chain(std::iter::once(' ')) {
        if ch.is_ascii_digit() || (ch == '-' && current.is_empty()) {
            current.push(ch);
        } else {
            if let Ok(n) = current.parse() {
                nums.push(n);
            }
            current.clear();
            if ch == '-' {
                current.push(ch);
            }
        }
    }
    nums
}

// grid[row][col]
pub fn grid(s: &str) -> Vec<Vec<char>> {
    s.lines().map(|line| line.chars().collect()).collect()
}

// up, right, down, left
pub const DIRS4: [(i64, i64); 4] = [(-1, 0), (0, 1), (1, 0), (0, -1)];

// same plus diagonals
pub const DIRS8: [(i64, i64); 8] = [
    (-1, -1), (-1, 0), (-1, 1),
    (0, -1),           (0, 1),
    (1, -1),  (1, 0),  (1, 1),
];

// move (r, c) by dir, None if it goes off the grid
pub fn step(r: usize, c: usize, dir: (i64, i64), rows: usize, cols: usize) -> Option<(usize, usize)> {
    let nr = r as i64 + dir.0;
    let nc = c as i64 + dir.1;
    if nr < 0 || nc < 0 || nr >= rows as i64 || nc >= cols as i64 {
        return None;
    }
    Some((nr as usize, nc as usize))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn ints_works() {
        assert_eq!(ints("x=-3, y=14 a-b 7"), vec![-3, 14, 7]);
        assert_eq!(ints("10-20"), vec![10, -20]);
    }
}
