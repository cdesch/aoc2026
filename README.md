# Advent of Code 2026 (Rust)

Per day, `inputs/dayNN/` holds:

- `example.txt`: sample input (committed, used by tests)
- `part1.txt`, `part2.txt`: puzzle input (gitignored)

New day: `./new_day.sh N` creates `src/bin/dayNN.rs` and empty files in `inputs/dayNN/`. Tests and runs skip any part whose file is missing or empty.

- Run: `cargo run --release --bin day01`
- Test: `cargo test --bin day01`
