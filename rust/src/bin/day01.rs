use std::collections::HashMap;

/// Count the frequency of each item in the iterator and return a HashMap of item -> count
fn count_frequencies<T: Eq + std::hash::Hash>(items: impl IntoIterator<Item = T>) -> HashMap<T, usize> {
    let mut counts = HashMap::new();
    for item in items {
        *counts.entry(item).or_insert(0) += 1;
    }
    counts
}


const DAY: u8 = 1;

fn part1(input: &str) -> usize {
    let items = input.lines();

    // Count the frequency of each line in the input, 
    let mut counts = count_frequencies(items)
        .into_iter()
        .collect::<Vec<_>>();

    // Sort the counts by frequency in descending order
    counts.sort_by_key(|b| std::cmp::Reverse(b.1));
    
    // println!("{:?}", counts);

    // return the top 3 ID's
    counts
        .iter()
        .take(3)
        .map(|(id, _count)| id.trim().parse::<usize>().expect("id should be a number"))
        .product()
}

fn part2(input: &str) -> usize {
    let items = input.lines();

    // Count the frequency of each line in the input, 
    let mut counts = count_frequencies(items)
        .into_iter()
        .collect::<Vec<_>>();

    // Sort the counts by frequency in ascending order
    counts.sort_by_key(|a| a.1);
    

    // return the top 3 ID's
    counts
        .iter()
        .take(3)
        .map(|(id, _count)| id.trim().parse::<usize>().expect("id should be a number"))
        .product()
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

    #[test]
    fn example() {
        if let Some(input) = aoc2026::try_input(DAY, "example") {
            assert_eq!(part1(&input), 186276); 
        }
    }

    #[test]
    fn part_1() {
        if let Some(input) = aoc2026::try_input(DAY, "part1") {
            assert_eq!(part1(&input), 57062816);
        }
    }

    #[test]
    fn part_2() {
        if let Some(input) = aoc2026::try_input(DAY, "part2") {
            assert_eq!(part2(&input), 163021374);
        }
    }



    #[test]
    fn count_frequencies_counts_repeats() {
        let counts = count_frequencies(vec![1, 2, 2, 3, 3, 3]);
        assert_eq!(counts.len(), 3);
        assert_eq!(counts[&1], 1);
        assert_eq!(counts[&2], 2);
        assert_eq!(counts[&3], 3);
    }

}
