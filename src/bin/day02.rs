const DAY: u8 = 2;

/// Day 2 solution for Advent of Code 2026

/// Enum for the encoded colors to names
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
#[repr(u8)]
enum Color {
    Red = b'r',
    Orange = b'o',
    Yellow = b'y',
    Green = b'g',
    Blue = b'b',
    Violet = b'v'
}

impl Color {
    fn as_char(self) -> char {
        self as u8 as char
    }
}

impl TryFrom<char> for Color {
    type Error = char;
    fn try_from(c: char) -> Result<Self, Self::Error> {
        match c {
            'r' => Ok(Color::Red),
            'o' => Ok(Color::Orange),
            'y' => Ok(Color::Yellow),
            'g' => Ok(Color::Green),
            'b' => Ok(Color::Blue),
            'v' => Ok(Color::Violet),
            other => Err(other),
        }
    }
}

/// Parse the puzzel input into a vector of characters
fn parse_input(input: &str) -> Vec<char> {
    input.chars().collect()
}


fn part1(input: &str) -> usize {
    let robot_waypoints_str  = String::from("roygbv");
    let robot_waypoints = robot_waypoints_str.chars().collect::<Vec<char>>();

    let robot_program = parse_input(input);

    let mut current_distance = 0;
    let mut current_waypoint_index = 0;

    // Iterate over the robot program and cumulatively update the distance between each waypoint 
    // and waypoint index accordingly and wrapping around the robot waypoints when reaching the end of the list
    for step in robot_program {

        current_waypoint_index = (current_waypoint_index + 1) % robot_waypoints.len();
        current_distance += 1;
        let mut moves = 1;

        //  keep walking while the current waypoint still isn't the one we want
        while robot_waypoints[current_waypoint_index] != step {
            // A full lap without a match means this color is not on the track at all
            assert!(moves < robot_waypoints.len(), "color {step:?} is not on the track");
            current_waypoint_index = (current_waypoint_index + 1) % robot_waypoints.len();
            current_distance += 1;
            moves += 1;
        }
    }
    
    
    current_distance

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

            assert_eq!(part1(&input), 11); // TODO: expected value from the puzzle
            assert_eq!(part1("roygbv"), 11); // TODO: expected value from the puzzle
            assert_eq!(part1("vbgyor"), 30); // TODO: expected value from the puzzle
            assert_eq!(part1("vvvvvv"), 35); // TODO: expected value from the puzzle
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
