const DAY: u8 = {{DAY}};

fn part1(input: &str) -> usize {
    input.lines().count()
}

fn part2(_input: &str) -> usize {
    0
}

fn main() {
    match aoc2026::try_input(DAY, "part1") {
        Some(input) => println!("part1: {}", part1(&input)),
        None => println!("part1: skipped (inputs/day{DAY:02}/part1.txt missing or empty)"),
    }
    match aoc2026::try_input(DAY, "part2") {
        Some(input) => println!("part2: {}", part2(&input)),
        None => println!("part2: skipped (inputs/day{DAY:02}/part2.txt missing or empty)"),
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    // Each test is a no-op while its input file is missing or empty.
    // Develop against `example` first, then fill in the answers for part_1 and part_2.
    #[test]
    fn example() {
        if let Some(input) = aoc2026::try_input(DAY, "example") {
            assert_eq!(part1(&input), 0); // TODO: expected value from the puzzle
        }
    }

    #[test]
    fn part_1() {
        if let Some(input) = aoc2026::try_input(DAY, "part1") {
            assert_eq!(part1(&input), 0); // TODO: your accepted answer
        }
    }

    #[test]
    fn part_2() {
        if let Some(input) = aoc2026::try_input(DAY, "part2") {
            assert_eq!(part2(&input), 0); // TODO: your accepted answer
        }
    }
}
