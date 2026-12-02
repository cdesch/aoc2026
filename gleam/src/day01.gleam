import gleam/dict
import gleam/int
import gleam/io
import gleam/list
import gleam/option.{None, Some}
import gleam/result
import gleam/string
import input

const day = 1

/// Count the frequency of each item and return (item, count) pairs
fn count_frequencies(items: List(String)) -> List(#(String, Int)) {
  items
  |> list.fold(dict.new(), fn(counts, item) {
    dict.upsert(counts, item, fn(count) {
      case count {
        Some(n) -> n + 1
        None -> 1
      }
    })
  })
  |> dict.to_list
}

/// Multiply the ids of the first 3 pairs
fn product_of_top_3(counts: List(#(String, Int))) -> Int {
  counts
  |> list.take(3)
  |> list.map(fn(pair) {
    pair.0
    |> string.trim
    |> int.parse
    |> result.lazy_unwrap(fn() { panic as "id should be a number" })
  })
  |> int.product
}

pub fn part1(input: String) -> Int {
  // Count the frequency of each line, sort by frequency in descending order
  input
  |> string.split("\n")
  |> count_frequencies
  |> list.sort(fn(a, b) { int.compare(b.1, a.1) })
  |> product_of_top_3
}

pub fn part2(input: String) -> Int {
  // Count the frequency of each line, sort by frequency in ascending order
  input
  |> string.split("\n")
  |> count_frequencies
  |> list.sort(fn(a, b) { int.compare(a.1, b.1) })
  |> product_of_top_3
}

pub fn main() {
  run("part1", part1)
  run("part2", part2)
}

fn run(name: String, solve: fn(String) -> Int) {
  case input.try_input(day, name) {
    Ok(contents) -> io.println(name <> ": " <> int.to_string(solve(contents)))
    Error(Nil) -> io.println(name <> ": skipped (input file missing or empty)")
  }
}
