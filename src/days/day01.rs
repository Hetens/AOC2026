//! Day 1: https://adventofcode.com/2026/day/1
use crate::utils::*;

/// Paste the puzzle's example here. `cargo d 1 e` runs on it.
pub const EXAMPLE: &str = "\
57
57
55
57
76
78
57
45
43
78
43
76
43
78
57
45
57
76
43
43
76
";

pub fn part1(input: &str) -> impl Display {
    let mut counts:HashMap<i64,i64>= HashMap::new();
    
    for line in input.lines() {
        let n: i64 = line.parse().unwrap();
        let r: &mut i64 = counts.entry(n).or_insert(0); // r points to the count in the map
        *r += 1 //update the actual count
        //*counts.entry(n).or_insert(0)+=1; shorthand
    }
    //I want to take the max 3
    let mut pairs: Vec<(i64,i64)> =counts.into_iter().collect();
    pairs.sort_by_key(|&(_,c)|Reverse(c));
    //pairs.sort_by(|a,b| b.1.cmp(&a.1));
    pairs.iter().take(3).map(|(k,_)| k).product::<i64>()
}

pub fn part2(input: &str) -> impl Display {
    let mut counts:HashMap<i64,i64>= HashMap::new();
    
    for line in input.lines() {
        let n: i64 = line.parse().unwrap();
        let r: &mut i64 = counts.entry(n).or_insert(0); // r points to the count in the map
        *r += 1 //update the actual count
        //*counts.entry(n).or_insert(0)+=1; shorthand
    }
    //I want to take the max 3
    let mut pairs: Vec<(i64,i64)> =counts.into_iter().collect();
    pairs.sort_by_key(|&(_,c)|c);
    //pairs.sort_by(|a,b| b.1.cmp(&a.1));
    pairs.iter().take(3).map(|(k,_)| k).product::<i64>()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    #[ignore] // delete this line once you fill in the expected answer
    fn part1_example() {
        assert_eq!(part1(EXAMPLE.trim_end()).to_string(), "186276");
    }

    #[test]
    #[ignore] // delete this line once you fill in the expected answer
    fn part2_example() {
        assert_eq!(part2(EXAMPLE.trim_end()).to_string(), "193050");
    }
}
