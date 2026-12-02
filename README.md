# Advent of Code 2026

Solutions per language in their own directory (`rust/`, `gleam/`; `elixir/` to come).
Inputs are shared by all languages in `inputs/dayNN/`:

- `example.txt`: sample input
- `part1.txt`, `part2.txt`: puzzle input (gitignored)

New day: `./new_day.sh N` creates the shared inputs, then runs `<lang>/new_day.sh N` for each language.
A new language needs its own directory with a `new_day.sh` that takes the day number.

Rust (from `rust/`): `cargo run --release --bin day01`, `cargo test --bin day01`.
Tests and runs skip any part whose input file is missing or empty.

Gleam (from `gleam/`): `gleam run -m day01`, `gleam test` (runs all days).
