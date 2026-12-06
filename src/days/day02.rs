//! Day 2: https://adventofcode.com/2026/day/2
use std::vec;

use crate::utils::*;

/// Paste the puzzle's example here. `cargo d 2 e` runs on it.
pub const EXAMPLE: &str = "\
roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv
";

pub fn part1(input: &str) -> impl Display {
    let track: HashMap<char, i64> = HashMap::from([
        ('r', 1), ('o', 2), ('y', 3), ('g', 4), ('b', 5), ('v', 6),
    ]);

    let code = input;
    let mut current: i64 = track[&'r']; // start on r
    let mut sum: i64 = 0;

    for co in code.chars() {
        let next = track[&co];
        let mut steps = (next - current).rem_euclid(6);
        if steps == 0 {
            steps = 6; // same colour: go all the way round
        }
        sum += steps;
        current = next;
    }

    sum
}

pub fn part2(input: &str) -> impl Display {
    let track: HashMap<char, i64> = HashMap::from([
        ('r', 1), ('o', 2), ('y', 3), ('g', 4), ('b', 5), ('v', 6),
    ]);
    let colours: Vec<char> = "roygbv".chars().collect();
    let mut counts: HashMap<char, i64> = HashMap::new();
    let code = input;
    let mut current: char = 'r'; // start on r
    let mut sum: i64 = 0;
    for letter in code.chars() {
        *counts.entry(letter).or_insert(0) += 1;
    }

    for _ in 0..code.len() {
        // you can travel at most 6 (same colour), then 5 (the one right before), ...
        let mut pos = track[&current];
        for steps in (1..=6).rev() {
            if steps < 6 {
                // step back one colour: r(1) wraps to v(6)
                pos = if pos == 1 { 6 } else { pos - 1 };
            }
            let before: char = colours[(pos - 1) as usize];

            if *counts.get(&before).unwrap_or(&0) > 0 {
                sum += steps;
                *counts.get_mut(&before).unwrap() -= 1;
                current = before;
                break;
            }
        }
    }

    sum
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
        assert_eq!(part2(EXAMPLE.trim_end()).to_string(), "283");
    }
}
