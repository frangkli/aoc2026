use aoc2026::{Day, days::day01::Day01};

#[divan::bench]
fn parse(bencher: divan::Bencher) {
    let input = super::expect_input::<Day01>();
    bencher.bench(|| Day01::parse(&input));
}

#[divan::bench]
fn part1(bencher: divan::Bencher) {
    let parsed = Day01::parse(&super::expect_input::<Day01>());
    bencher.bench(|| Day01::part1(&parsed));
}

#[divan::bench]
fn part2(bencher: divan::Bencher) {
    let parsed = Day01::parse(&super::expect_input::<Day01>());
    bencher.bench(|| Day01::part2(&parsed));
}
