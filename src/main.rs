// cargo d 3      -> day 3 on inputs/day03.txt
// cargo d 3 e    -> day 3 on the EXAMPLE in src/days/day03.rs
// cargo d all    -> every day that has an input

#[allow(unused)]
mod days;
mod utils;

use days::*;
use std::fmt::Display;
use std::time::Instant;
use std::{env, fs, process};

fn main() {
    let args: Vec<String> = env::args().skip(1).collect();
    if args.is_empty() {
        println!("usage: cargo d <day> [e]");
        return;
    }

    if args[0] == "all" {
        for day in 1..=12 {
            if fs::metadata(input_path(day)).is_ok() {
                run_day(day, false);
            }
        }
        return;
    }

    // accepts "3" or "day03" (Zed passes the file name)
    let day: u32 = args[0].trim_start_matches("day").parse().expect("day should be a number");
    let use_example = args.len() > 1 && args[1] == "e";
    run_day(day, use_example);
}

fn run_day(day: u32, use_example: bool) {
    let input = if use_example {
        println!("Day {day} (example)");
        example(day).trim_end().to_string()
    } else {
        println!("Day {day}");
        read_input(day)
    };

    match day {
        1 => solve(&input, day01::part1, day01::part2),
        2 => solve(&input, day02::part1, day02::part2),
        3 => solve(&input, day03::part1, day03::part2),
        4 => solve(&input, day04::part1, day04::part2),
        5 => solve(&input, day05::part1, day05::part2),
        6 => solve(&input, day06::part1, day06::part2),
        7 => solve(&input, day07::part1, day07::part2),
        8 => solve(&input, day08::part1, day08::part2),
        9 => solve(&input, day09::part1, day09::part2),
        10 => solve(&input, day10::part1, day10::part2),
        11 => solve(&input, day11::part1, day11::part2),
        12 => solve(&input, day12::part1, day12::part2),
        _ => println!("day {day} isn't set up"),
    }
}

fn example(day: u32) -> &'static str {
    match day {
        1 => day01::EXAMPLE,
        2 => day02::EXAMPLE,
        3 => day03::EXAMPLE,
        4 => day04::EXAMPLE,
        5 => day05::EXAMPLE,
        6 => day06::EXAMPLE,
        7 => day07::EXAMPLE,
        8 => day08::EXAMPLE,
        9 => day09::EXAMPLE,
        10 => day10::EXAMPLE,
        11 => day11::EXAMPLE,
        12 => day12::EXAMPLE,
        _ => "",
    }
}

// 'a ties the answers to the input, since part1/part2 return `impl Display`
fn solve<'a, A, B>(input: &'a str, part1: fn(&'a str) -> A, part2: fn(&'a str) -> B)
where
    A: Display,
    B: Display,
{
    let start = Instant::now();
    let answer = part1(input);
    println!("  part 1: {answer}  ({:.2?})", start.elapsed());

    let start = Instant::now();
    let answer = part2(input);
    println!("  part 2: {answer}  ({:.2?})", start.elapsed());
}

fn input_path(day: u32) -> String {
    format!("{}/inputs/day{day:02}.txt", env!("CARGO_MANIFEST_DIR"))
}

fn read_input(day: u32) -> String {
    let path = input_path(day);
    if fs::metadata(&path).is_err() {
        download(day, &path);
    }
    fs::read_to_string(&path).unwrap().trim_end().to_string()
}

// grabs the input from adventofcode.com if there's a session cookie in .session
fn download(day: u32, path: &str) {
    let session_file = format!("{}/.session", env!("CARGO_MANIFEST_DIR"));
    let Ok(session) = fs::read_to_string(session_file) else {
        eprintln!("no input at {path} (paste it in, or add a .session file)");
        process::exit(1);
    };

    let url = format!("https://adventofcode.com/2026/day/{day}/input");
    let cookie = format!("session={}", session.trim());
    let status = process::Command::new("curl")
        .args(["-sf", "-b", &cookie, "-o", path, &url])
        .status()
        .unwrap();

    if !status.success() {
        eprintln!("couldn't download day {day} (not out yet, or session expired?)");
        process::exit(1);
    }
}
