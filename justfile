default:
  @just --list

alias b := build
build:
  cargo build --release

alias r := run
run day:
  cargo run --release -- {{day}}

alias t := test
test day:
  #!/usr/bin/env bash
  set -euo pipefail
  DAY_PAD=$(printf "%02d" "$((10#{{day}}))")
  cargo test --lib "days::day${DAY_PAD}::"

check:
  cargo fmt --check
  cargo clippy --all-targets -- -D warnings
  cargo test

bench day:
  #!/usr/bin/env bash
  set -euo pipefail
  DAY_PAD=$(printf "%02d" "$((10#{{day}}))")
  cargo bench --bench days -- "day${DAY_PAD}"
