//! Day 4: https://adventofcode.com/2026/day/4
use std::iter::Enumerate;

use crate::utils::*;

/// Paste the puzzle's example here. `cargo d 4 e` runs on it.
pub const EXAMPLE: &str = "\
rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r
";

pub fn part1(input: &str) -> impl Display {
    let mut min_inst: i32 = 0;
    let barcode: Vec<&str> = input.lines().collect();
    for j in barcode {
        for i in 1..=j.len() {
            let mut pattern: Vec<Option<char>> = vec![None; i];
            let mut valid = true;
            for (k, ch) in j.chars().enumerate() {
                if ch == '?' {
                    continue;
                }
                let slot = k % i;
                match pattern[slot] {
                    None => pattern[slot] = Some(ch),
                    Some(existing) if existing != ch => {
                        valid = false;
                        break;
                    }
                    _ => {}
                }
            }
            if valid {
                min_inst += i as i32;
                break;
            }
        }
    }
    min_inst
}

pub fn part2(input: &str) -> impl Display {
    let mut min_inst: i32 = 0;
    let barcode: Vec<&str> = input.lines().collect();
    let mut final_str=String::new();
    for j in barcode {
        final_str.push_str(j);
    }
    for i in 1..=final_str.len() {
        let mut pattern: Vec<Option<char>> = vec![None; i];
        let mut valid = true;
        for (k, ch) in final_str.chars().enumerate() {
            if ch == '?' {
                continue;
            }
            let slot = k % i;
            match pattern[slot] {
                None => pattern[slot] = Some(ch),
                Some(existing) if existing != ch => {
                    valid = false;
                    break;
                }
                _ => {}
            }
        }
        if valid {
            min_inst += i as i32;
            break;
        }
    }
    
    min_inst
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore] // delete this line once you fill in the expected answer
    fn part1_example() {
        assert_eq!(part1(EXAMPLE.trim_end()).to_string(), "16");
    }

    #[test]
    #[ignore] // delete this line once you fill in the expected answer
    fn part2_example() {
        assert_eq!(part2(EXAMPLE.trim_end()).to_string(), "?");
    }
}
