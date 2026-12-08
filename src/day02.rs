#![cfg(feature = "day02")]

pub fn day02(input: &str) {
    println!("Day 02");
    println!(" part1: {}", part1(input));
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

    fn distance(&self, other: Color) -> i32 {
        let d = (other.idx() - self.idx()).rem_euclid(6);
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
    42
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
    fn test_color(#[case] from: Color, #[case] to: Color, #[case] expected: i32) {
        assert_eq!(from.distance(to), expected)
    }
}
