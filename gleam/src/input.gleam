import gleam/int
import gleam/result
import gleam/string
import simplifile

/// Reads `../inputs/dayNN/<name>.txt` (`example`, `part1` or `part2`).
/// Returns Error(Nil) when the file is missing or blank, so callers can skip.
pub fn try_input(day: Int, name: String) -> Result(String, Nil) {
  let day_dir = "day" <> string.pad_start(int.to_string(day), 2, "0")
  simplifile.read("../inputs/" <> day_dir <> "/" <> name <> ".txt")
  |> result.replace_error(Nil)
  |> result.try(fn(contents) {
    case string.trim(contents) {
      "" -> Error(Nil)
      _ -> Ok(contents)
    }
  })
}
