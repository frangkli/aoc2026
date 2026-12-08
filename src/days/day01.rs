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

impl Counts {
    // Optimization 3:
    // Mask the index into 0..ID_LIMIT so compiler can drop the bounds
    // check without unsafe. Out-of-range IDs wrap instead of panicking.
    const fn bump(&mut self, id: usize) {
        self.0[id & (ID_LIMIT - 1)] += 1;
    }
}

fn digit(b: u8) -> usize {
    usize::from(b - b'0')
}

impl Day for Day01 {
    const DAY: u8 = 1;
    type Parsed = Counts;
    type Output = u64;

    fn parse(input: &str) -> Counts {
        let mut counts = Counts([0; ID_LIMIT]);

        // Optimization 2:
        // Replace lines() + str::parse with manual as_bytes() loop
        let mut rest: &[u8] = input.as_bytes();
        while !rest.is_empty() {
            // Optimization 5:
            // Fast path for 3-digit reads, applicable to all input lines so branch predictor
            // always guesses correctly. Assumes no blank lines.
            if let Some((&[a, b, c, b'\n'], tail)) = rest.split_first_chunk::<4>()
                && b != b'\n'
            {
                let num = digit(a) * 100 + digit(b) * 10 + digit(c);
                counts.bump(num);
                rest = tail;
                continue;
            }

            let len = rest
                .iter()
                .position(|&b| b == b'\n')
                .expect("line must end with \\n");
            let (line, tail) = rest.split_at(len);
            let curr = line.iter().fold(0, |acc, &b| acc * 10 + digit(b));
            counts.bump(curr);
            rest = &tail[1..];
        }
        counts
    }

    fn part1(parsed: &Counts) -> u64 {
        product_of_top3(parsed, Reverse)
    }

    fn part2(parsed: &Counts) -> u64 {
        product_of_top3(parsed, identity)
    }
}

type Slot = Option<(NonZeroU16, u16)>;

// Optimization 4:
// use NonZeroU16 for niche layout to shrink option tuple from 6 bytes to 4 bytes
fn product_of_top3<K: Ord>(counts: &Counts, key: impl Fn(NonZeroU16) -> K) -> u64 {
    let mut top3: [Slot; 3] = [None; 3];

    for (value, count) in (0u16..)
        .zip(&counts.0)
        .filter_map(|(v, &c)| NonZeroU16::new(c).map(|c| (v, c)))
    {
        let k = key(count);

        // Optimization 6:
        // Most elements don't beat the worst kept slot, so reject early
        let beats = |slot: &Slot| slot.is_none_or(|(kept, _)| k < key(kept));
        if !beats(&top3[2]) {
            continue;
        }

        let i = top3[..2].partition_point(|slot| !beats(slot));
        top3[i..].rotate_right(1);
        top3[i] = Some((count, value));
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
