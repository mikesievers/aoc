#![cfg(feature = "day02")]

use itertools::Itertools;
use std::{collections::HashMap, fs::read_to_string};

pub fn day02(input: &str) {
    println!("Day 02");
    let data = read_to_string(input).expect("Could not read input data");
    println!(" part1: {}", part1(&data));
    println!(" part2: {}", part2(&data));
}

#[derive(Copy, Clone, PartialEq, Eq, PartialOrd, Ord, Hash)]
enum Color {
    R,
    O,
    Y,
    G,
    B,
    V,
}

impl Color {
    fn idx(self) -> i32 {
        self as i32
    }

    fn distance(self, other: Color) -> u64 {
        let d = (other.idx() - self.idx()).rem_euclid(6) as u64;
        if d == 0 { 6 } else { d }
    }

    fn from(c: char) -> Self {
        match c {
            'r' => Color::R,
            'o' => Color::O,
            'y' => Color::Y,
            'g' => Color::G,
            'b' => Color::B,
            'v' => Color::V,
            _ => panic!("Unexpected color"),
        }
    }
}

fn part1(input: &str) -> u64 {
    let (sum, _) = input
        .trim()
        .chars()
        .map(Color::from)
        .fold((0_u64, Color::R), |(sum, last_col), current_col| {
            (sum + last_col.distance(current_col), current_col)
        });
    sum
}

fn part2(input: &str) -> u64 {
    let mut sum = 0;

    // determine how many of each color
    let mut freqs: HashMap<Color, u64> = input
        .trim()
        .chars()
        .sorted()
        .map(Color::from)
        .dedup_with_count()
        .map(|(x, y)| (y, x as u64))
        .collect();
    // start with red
    let mut position = Color::R;
    // for all remaining program colors,...
    loop {
        let available_colors: Vec<_> = freqs.keys().copied().collect();
        if available_colors.is_empty() {
            break;
        }
        // choose the one with the biggest distance
        let (distance, max_color) = available_colors
            .iter()
            .map(|&c| (position.distance(c), c))
            .max_by(|a, b| Ord::cmp(&a.0, &b.0))
            .expect("There must be at least one color with one maximum.");

        // sum this distance + remaining-1 * 6
        let nr_of_this_color = freqs
            .get(&max_color)
            .expect("The color must exist in the hash.");
        sum += distance + 6 * (nr_of_this_color - 1);

        // remove the color from the hash
        freqs.remove(&max_color);

        // update the position
        position = max_color;
    }
    sum
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case("roygbv", 11)]
    #[case("vbgyor", 30)]
    #[case("vvvvvv", 35)]
    fn test_part1(#[case] input: &str, #[case] expected: u64) {
        assert_eq!(part1(input), expected);
    }

    #[rstest]
    #[case("rybryb", 32)]
    #[case("vrvbvg", 33)]
    #[case("groovyyoyo", 55)]
    #[case("roygbvroygbvroygbv", 103)]
    fn test_part2(#[case] input: &str, #[case] expected: u64) {
        assert_eq!(part2(input), expected);
    }

    #[rstest]
    #[case(Color::O, Color::G, 2)]
    #[case(Color::O, Color::O, 6)]
    #[case(Color::V, Color::B, 5)]
    fn test_color(#[case] from: Color, #[case] to: Color, #[case] expected: u64) {
        assert_eq!(from.distance(to), expected);
    }
}
