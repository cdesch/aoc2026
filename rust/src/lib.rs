use std::fs;

/// Reads `../inputs/dayNN/<name>.txt` (`example`, `part1` or `part2`).
/// Returns None when the file is missing or blank, so callers can skip.
pub fn try_input(day: u8, name: &str) -> Option<String> {
    let path = format!("{}/../inputs/day{day:02}/{name}.txt", env!("CARGO_MANIFEST_DIR"));
    fs::read_to_string(path).ok().filter(|s| !s.trim().is_empty())
}
