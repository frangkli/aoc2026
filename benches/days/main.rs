use aoc2026::{Day, load_input};

mod day01;

fn main() {
    divan::main();
}

fn expect_input<D: Day>() -> String {
    load_input::<D>().expect("Could not read input")
}
