/// Day 2 solution for Advent of Code 2026

const DAY: u8 = 2;


/// Parse the puzzel input into a vector of characters
fn parse_input(input: &str) -> Vec<char> {
    input.chars().collect()
}


fn part1(input: &str) -> usize {
    let robot_waypoints = "roygbv".chars().collect::<Vec<char>>();
    let waypoint_count = robot_waypoints.len();

    let robot_program = parse_input(input);

    let mut current_distance = 0;
    let mut current_waypoint_index = 0;

    // Walk the track once per step of the robot program, accumulating the distance
    // traveled and wrapping around the waypoints at the end of the track.
    for step in robot_program {
        let mut moves = 0;

        // Advance before testing, so a step naming the color we are parked on costs a
        // full lap rather than zero.
        loop {
            current_waypoint_index = (current_waypoint_index + 1) % waypoint_count;
            current_distance += 1;
            moves += 1;

            if robot_waypoints[current_waypoint_index] == step {
                break;
            }
            // A full lap without a match means this color is not on the track at all.
            assert!(moves < waypoint_count, "color {step:?} is not on the track");
        }
    }

    current_distance
}

fn part2(input: &str) -> usize {
    let robot_waypoints = "roygbv".chars().collect::<Vec<char>>();
    let waypoint_count = robot_waypoints.len();

    // Count how many instructions of each color are left to use
    let mut remaining_steps = vec![0; waypoint_count];
    for step in parse_input(input) {
        let index = robot_waypoints
            .iter()
            .position(|&waypoint| waypoint == step)
            .unwrap_or_else(|| panic!("color {step:?} is not on the track"));
        remaining_steps[index] += 1;
    }

    let mut current_distance = 0;
    let mut current_waypoint_index = 0;

    // Always take the instruction that moves the robot the furthest
    while remaining_steps.iter().any(|&count| count > 0) {
        // Distance to each waypoint, a step onto the color we are parked on is a full lap
        let distance_to = |index: usize| {
            (index + waypoint_count - current_waypoint_index - 1) % waypoint_count + 1
        };

        let furthest_index = (0..waypoint_count)
            .filter(|&index| remaining_steps[index] > 0)
            .max_by_key(|&index| distance_to(index))
            .expect("there should be a step left");

        current_distance += distance_to(furthest_index);
        remaining_steps[furthest_index] -= 1;
        current_waypoint_index = furthest_index;
    }

    current_distance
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
        assert_eq!(part1("roygbv"), 11); 
        assert_eq!(part1("vbgyor"), 30); 
        assert_eq!(part1("vvvvvv"), 35); 
    }

    #[test]
    fn example_part_2() {
        assert_eq!(part2("rybryb"), 32);
        assert_eq!(part2("vrvbvg"), 33);
        assert_eq!(part2("groovyyoyo"), 55);
        assert_eq!(part2("roygbvroygbvroygbv"), 103);
    }

    #[test]
    fn part_1() {
        if let Some(input) = aoc2026::try_input(DAY, "part1") {
            assert_eq!(part1(&input), 3568);
        }
    }

    #[test]
    fn part_2() {
        if let Some(input) = aoc2026::try_input(DAY, "part2") {
            assert_eq!(part2(&input), 5845);
        }
    }
}
