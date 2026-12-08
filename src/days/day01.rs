use std::{cmp::Reverse, convert::identity, num::NonZeroU32};

use crate::Day;

const ID_LIMIT: usize = 1000;

pub struct Day01;

pub struct Counts([u32; ID_LIMIT]);

impl Day for Day01 {
    const DAY: u8 = 1;
    type Parsed = Counts;
    type Output = u64;

    fn parse(input: &str) -> Counts {
        let mut counts = [0; ID_LIMIT];
        for line in input.lines() {
            let n: usize = line
                .parse()
                .unwrap_or_else(|e| panic!("bad line {line:?}: {e}"));
            let slot = counts
                .get_mut(n)
                .unwrap_or_else(|| panic!("value {n} out of range 0..{ID_LIMIT}"));
            *slot += 1;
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

fn product_of_top3<K: Ord>(counts: &Counts, key: impl Fn(NonZeroU32) -> K) -> u64 {
    let mut top3: [Option<(NonZeroU32, u16)>; 3] = [None; 3];

    const {
        assert!(ID_LIMIT <= u16::MAX as usize + 1, "values must fit in u16");
    }
    for (v, c) in (0u16..)
        .zip(&counts.0)
        .filter_map(|(v, &c)| NonZeroU32::new(c).map(|c| (v, c)))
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
