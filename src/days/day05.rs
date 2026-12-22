//! Day 5: https://adventofcode.com/2026/day/5
use crate::utils::*;

/// Paste the puzzle's example here. `cargo d 5 e` runs on it.
pub const EXAMPLE: &str = "\
[9] [oct] [bksp]
";

fn press(button: &str, value: u64) -> u64 {
    if button == "oct" {
        format!("{value:o}").parse().unwrap()
    } else if button == "bksp" {
        value / 10
    } else if let Some((a, b)) = button.split_once("->") {
        value.to_string().replace(a, b).parse().unwrap()
    } else if let Some(n) = button.strip_prefix('*') {
        value * n.parse::<u64>().unwrap()
    } else if let Some(n) = button.strip_prefix('/') {
        value / n.parse::<u64>().unwrap()
    } else {
        format!("{value}{button}").parse().unwrap()
    }
}

pub fn part1(input: &str) -> impl Display {
    let buttons: Vec<&str> = input
        .split_whitespace()
        .map(|b| b.trim_matches(['[', ']']))
        .collect();

    let mut seen = HashSet::from([0u64]);
    let mut frontier = vec![0u64];

    for _ in 0..3 {
        let mut next = Vec::new();
        for &value in &frontier {
            for button in &buttons {
                let result = press(button, value);
                if seen.insert(result) {
                    next.push(result);
                }
            }
        }
        frontier = next;
    }

    seen.iter().sum::<u64>()
}
pub fn part2(input: &str) -> impl Display {
    let buttons: Vec<&str> = input
        .split_whitespace()
        .map(|b| b.trim_matches(['[', ']']))
        .collect();

    let mut seen = HashSet::from([0u64]);
    let mut frontier = vec![0u64];

    while !frontier.is_empty() {
        let mut next = Vec::new();
        for &value in &frontier {
            for button in &buttons {
                let result = press(button, value);
                if result <= 9999 && seen.insert(result) {
                    next.push(result);
                }
            }
        }
        frontier = next;
    }

    seen.iter().sum::<u64>()
}
#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore] // delete this line once you fill in the expected answer
    fn part1_example() {
        assert_eq!(part1(EXAMPLE.trim_end()).to_string(), "?");
    }

    #[test]
    #[ignore] // delete this line once you fill in the expected answer
    fn part2_example() {
        assert_eq!(part2(EXAMPLE.trim_end()).to_string(), "?");
    }
}
