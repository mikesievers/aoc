#![cfg(feature = "day05")]

use std::fs::read_to_string;

pub fn day05(path: &str) {
    println!("Day 05");
    let input = read_to_string(path).expect("Coult not read input file.");
    println!(" part1: {}", part1(&input));
    // println!(" part2: {}", part2(&input));
}

fn part1(input: &str) -> u64 {
    42
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        assert_eq!(part1(input), 4268);
    }
}
