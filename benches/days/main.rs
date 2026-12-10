use aoc2026::{Day, days::day01::Day01, load_input};

macro_rules! define_benches {
    ($($module:ident: $day:ty),* $(,)?) => {
        $(
            mod $module {
                use super::*;

                #[divan::bench]
                fn parse(bencher: divan::Bencher) {
                    let input = expect_input::<$day>();
                    bencher.bench(|| <$day>::parse(&input));
                }

                #[divan::bench]
                fn part1(bencher: divan::Bencher) {
                    let parsed = <$day>::parse(&expect_input::<$day>());
                    bencher.bench(|| <$day>::part1(&parsed));
                }

                #[divan::bench]
                fn part2(bencher: divan::Bencher) {
                    let parsed = <$day>::parse(&expect_input::<$day>());
                    bencher.bench(|| <$day>::part2(&parsed));
                }
            }
        )*
    };
}

fn main() {
    divan::main();
}

fn expect_input<D: Day>() -> String {
    load_input::<D>().expect("Could not read input")
}

define_benches!(
    day01: Day01,
);
