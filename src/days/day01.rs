use std::{cmp::Reverse, convert::identity, num::NonZeroU16};

use crate::Day;

const ID_LIMIT: usize = 1024;
const _: () = assert!(
    ID_LIMIT.is_power_of_two(),
    "ID_LIMIT must be a power of two for the index mask"
);
const _: () = assert!(ID_LIMIT <= u16::MAX as usize + 1, "values must fit in u16");

pub struct Day01;

// Optimization 1:
// Use u16 instead of u32 for narrower number type, safe with input <= 65,535 lines
pub struct Counts([u16; ID_LIMIT]);

impl Day for Day01 {
    const DAY: u8 = 1;
    type Parsed = Counts;
    type Output = u64;

    fn parse(input: &str) -> Counts {
        let mut counts = [0; ID_LIMIT];

        // Optimization 2:
        // Replace lines() + str::parse with manual as_bytes() loop
        let mut curr = 0u16;
        for byte in input.as_bytes() {
            if *byte == b'\n' {
                // Optimization 3:
                // Mask the index into 0..ID_LIMIT so compiler can drop the bounds
                // check without unsafe. Out-of-range IDs wrap instead of panicking.
                counts[usize::from(curr) & (ID_LIMIT - 1)] += 1;
                curr = 0;
                continue;
            }
            curr = curr * 10 + u16::from(*byte - b'0');
        }
        Counts(counts)
    }

    fn part1(parsed: &Counts) -> u64 {
        product_of_top3(parsed, Reverse)
    }

    fn part2(parsed: &Counts) -> u64 {
        product_of_top3(parsed, identity)
    }
}

// Optimization 4:
// use NonZeroU16 for niche layout to shrink option tuple from 6 bytes to 4 bytes
fn product_of_top3<K: Ord>(counts: &Counts, key: impl Fn(NonZeroU16) -> K) -> u64 {
    let mut top3: [Option<(NonZeroU16, u16)>; 3] = [None; 3];

    for (v, c) in (0u16..)
        .zip(&counts.0)
        .filter_map(|(v, &c)| NonZeroU16::new(c).map(|c| (v, c)))
    {
        let k = key(c);
        if let Some(i) = top3
            .iter()
            .position(|s| s.is_none_or(|(tc, _)| k < key(tc)))
        {
            top3[i..].rotate_right(1);
            top3[i] = Some((c, v));
        }
    }
    top3.iter()
        .map(|s| u64::from(s.expect("need at least 3 distinct values").1))
        .product()
}

#[cfg(test)]
mod tests {
    use super::*;
    const EXAMPLE: &str = include_str!(concat!(
        env!("CARGO_MANIFEST_DIR"),
        "/inputs/day01_input_small.txt"
    ));

    #[test]
    fn part1_example() {
        let parsed = Day01::parse(EXAMPLE);
        assert_eq!(Day01::part1(&parsed), 186_276);
    }

    #[test]
    fn part2_example() {
        let parsed = Day01::parse(EXAMPLE);
        assert_eq!(Day01::part2(&parsed), 193_050);
    }
}
