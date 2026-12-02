fn part1(input: &str) -> usize {
    input.lines().count()
}

fn part2(_input: &str) -> usize {
    0
}

fn main() {
    let input = aoc2026::input(1);
    println!("part1: {}", part1(&input));
    println!("part2: {}", part2(&input));
}

#[cfg(test)]
mod tests {
    use super::*;
    const EXAMPLE: &str = "";

    #[test]
    fn example1() {
        assert_eq!(part1(EXAMPLE), 0);
    }
}
