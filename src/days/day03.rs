//! Day 3: https://adventofcode.com/2026/day/3
use crate::utils::*;

/// Paste the puzzle's example here. `cargo d 3 e` runs on it.
pub const EXAMPLE: &str = "\
#.###
.##.#
##.##
.#.#.
.##.#
";

pub fn part1(input: &str) -> impl Display {
    let g: Vec<Vec<char>> = grid(input);
    // what grid does is  let g: Vec<Vec<char>> = input.lines().map(|line| line.chars().collect()).collect();
    let m = g.len();    // rows
    let n = g[0].len(); // columns

    let mut cur_tree = (0,0);
    let mut squares = 0;
    let mut delta:usize = 0;
    
    let mut squares = 0;

    for i in 0..m {
        for j1 in 0..n {
            for j2 in (j1 + 1)..n {
                if g[i][j1] == '#' && g[i][j2] == '#' {
                    let delta = j2 - j1; // j2 > j1, so never negative
                    if i + delta < m && g[i + delta][j1] == '#' && g[i + delta][j2] == '#' {
                        squares += 1;
                    }
                }
            }
        }
    }
    squares
}

pub fn part2(input: &str) -> impl Display {
    let g: Vec<Vec<char>> = grid(input);
    // what grid does is  let g: Vec<Vec<char>> = input.lines().map(|line| line.chars().collect()).collect();
    let m = g.len();    // rows
    let n = g[0].len(); // columns

    // every '#' as (row, col), signed so differences can be negative
    let mut trees: Vec<(i64, i64)> = Vec::new();
    for i in 0..m {
        for j in 0..n {
            if g[i][j] == '#' {
                trees.push((i as i64, j as i64));
            }
        }
    }

    // true if (r, c) is inside the grid and is a '#'
    let is_tree = |r: i64, c: i64| -> bool {
        r >= 0 && c >= 0 && r < m as i64 && c < n as i64 && g[r as usize][c as usize] == '#'
    };

    let mut squares = 0;
    for &(r1, c1) in &trees {   
        for &(r2, c2) in &trees {
            if (r1, c1) == (r2, c2) {
                continue;
            }
            // side from tree 1 to tree 2
            let delta_y = r2 - r1;
            let delta_x = c2 - c1;
            // turn that side 90 degrees to get the other two corners
            if is_tree(r2 + delta_x, c2 - delta_y) && is_tree(r1 + delta_x, c1 - delta_y) {
                squares += 1;
            }
        }
    }

    // each square is found once from each of its 4 sides
    squares / 4
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore] // delete this line once you fill in the expected answer
    fn part1_example() {
        assert_eq!(part1(EXAMPLE.trim_end()).to_string(), "1");
    }

    #[test]
    #[ignore] // delete this line once you fill in the expected answer
    fn part2_example() {
        assert_eq!(part2(EXAMPLE.trim_end()).to_string(), "5");
    }
}
