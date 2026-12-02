import day01
import input

// Each test is a no-op while its input file is missing or empty.
// Develop against `example` first, then fill in the answers for part_1 and part_2.
pub fn example_test() {
  case input.try_input(1, "example") {
    Ok(contents) -> {
      assert day01.part1(contents) == 186_276
    }
    Error(Nil) -> Nil
  }
}

pub fn part_1_test() {
  case input.try_input(1, "part1") {
    Ok(contents) -> {
      assert day01.part1(contents) == 57_062_816
    }
    Error(Nil) -> Nil
  }
}

pub fn part_2_test() {
  case input.try_input(1, "part2") {
    Ok(contents) -> {
      assert day01.part2(contents) == 163_021_374
    }
    Error(Nil) -> Nil
  }
}
