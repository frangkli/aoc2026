pub mod days;

pub const MAX_DAY: u8 = 12;

pub trait Day {
    const DAY: u8;
    type Parsed;
    type Output: std::fmt::Display;

    fn parse(input: &str) -> Self::Parsed;
    fn part1(parsed: &Self::Parsed) -> Self::Output;
    fn part2(parsed: &Self::Parsed) -> Self::Output;
}
