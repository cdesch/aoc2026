use std::fs;

/// Reads `inputs/dayNN.txt` (puzzle input, gitignored) relative to the crate root.
pub fn input(day: u8) -> String {
    let path = format!("{}/inputs/day{day:02}.txt", env!("CARGO_MANIFEST_DIR"));
    fs::read_to_string(&path).unwrap_or_else(|e| panic!("cannot read {path}: {e}"))
}
