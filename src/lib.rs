use std::{
    fs, io,
    path::{Path, PathBuf},
};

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

#[must_use]
pub fn input_path<D: Day>() -> PathBuf {
    Path::new(env!("CARGO_MANIFEST_DIR"))
        .join("inputs")
        .join(format!("day{:02}_input_large.txt", D::DAY))
}

pub fn load_input<D: Day>() -> io::Result<String> {
    fs::read_to_string(input_path::<D>())
}
