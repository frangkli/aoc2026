use std::{
    fs,
    path::Path,
    process::ExitCode,
    time::{Duration, Instant},
};

use aoc2026::{Day, MAX_DAY, days::day01::Day01};
use clap::Parser;

/// Advent of code solution executor
#[derive(Parser)]
#[command(version, about)]
struct Cli {
    /// Advent of code day number
    #[arg(value_parser = clap::value_parser!(u8).range(1..=i64::from(MAX_DAY)))]
    day: u8,
}

fn time<R>(func: impl FnOnce() -> R) -> (R, Duration) {
    let start = Instant::now();
    let result = std::hint::black_box(func());
    let elapsed = start.elapsed();
    (result, elapsed)
}

fn run<D: Day>(input: &str) {
    let (parsed, parse_time) = time(|| D::parse(input));

    let (part1_result, part1_time) = time(|| D::part1(&parsed));
    println!("part1: {part1_result}");

    let (part2_result, part2_time) = time(|| D::part2(&parsed));
    println!("part2: {part2_result}");

    println!("Durations:");
    println!("parse | {parse_time:>8.2?}");
    println!("part1 | {part1_time:>8.2?}");
    println!("part2 | {part2_time:>8.2?}");
}

fn execute<D: Day>() -> ExitCode {
    const { assert!(1 <= D::DAY && D::DAY <= MAX_DAY, "Invalid day") };
    let input_path = Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("inputs")
        .join(format!("day{:02}_input_large.txt", D::DAY));
    let input = match fs::read_to_string(&input_path) {
        Ok(input) => input,
        Err(err) => {
            eprintln!("Could not read {}: {err}", input_path.display());
            return ExitCode::FAILURE;
        }
    };
    run::<D>(&input);
    ExitCode::SUCCESS
}

fn main() -> ExitCode {
    let cli = Cli::parse();

    match cli.day {
        Day01::DAY => execute::<Day01>(),
        d => {
            eprintln!("Haven't solved day {d} yet.");
            ExitCode::FAILURE
        }
    }
}
