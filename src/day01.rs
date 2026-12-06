#![cfg(feature = "day01")]

use itertools::Itertools;
use std::fs::read_to_string;

pub fn day01(input: &str) {
    println!("Day 01");
    println!(" part1: {}", part1(input));
    println!(" part2: {}", part2(input));
}

fn part1(input: &str) -> u64 {
    let data = read_to_string(input).unwrap();
    let ids: Vec<u64> = data.lines().filter_map(|x| x.parse::<u64>().ok()).collect();

    ids.iter()
        .sorted()
        .dedup_with_count()
        .sorted_by(|a, b| Ord::cmp(&b.0, &a.0))
        .map(|(_, b)| b)
        .take(3)
        .product()
}

fn part2(input: &str) -> u64 {
    let data = read_to_string(input).unwrap();
    let ids: Vec<u64> = data.lines().filter_map(|x| x.parse::<u64>().ok()).collect();

    ids.iter()
        .sorted()
        .dedup_with_count()
        .sorted_by(|a, b| Ord::cmp(&a.0, &b.0))
        .map(|(_, b)| b)
        .take(3)
        .product()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        assert_eq!(part1("input/day01_sample.txt"), 186_276);
    }

    #[test]
    fn test_part2() {
        assert_eq!(part2("input/day01_sample.txt"), 193_050);
    }
}
