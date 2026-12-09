#![cfg(feature = "day02")]

use std::fs::read_to_string;

pub fn day02(input: &str) {
    println!("Day 02");
    let data = read_to_string(input).expect("Could not read input data");
    println!(" part1: {}", part1(&data));
    // println!(" part2: {}", part2(input));
}

#[derive(Copy, Clone)]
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
    #[case(Color::O, Color::G, 2)]
    #[case(Color::O, Color::O, 6)]
    #[case(Color::V, Color::B, 5)]
    fn test_color(#[case] from: Color, #[case] to: Color, #[case] expected: u64) {
        assert_eq!(from.distance(to), expected);
    }
}
