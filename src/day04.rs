#![cfg(feature = "day04")]

use std::{collections::HashSet, fs::read_to_string};

use itertools::Itertools;

pub fn day04(path: &str) {
    println!("Day 04");
    let data = read_to_string(path).expect("Could not open input file");
    println!(" part1: {}", part1(&data));
    println!(" part2: {}", part2(&data));
}

fn part1(data: &str) -> u64 {
    data.trim().lines().map(base_len_for_line).sum()
}

fn part2(data: &str) -> u64 {
    let one_line: String = data
        .chars()
        .filter(|c| ['r', 'o', 'y', 'g', 'b', 'v', '?'].contains(c))
        .collect();

    base_len_for_line(&one_line)
}

fn base_len_for_line(data: &str) -> u64 {
    // We need to look for the smallest possible string that reprpoduces the input bz repetition
    let mut base_len = 0;
    'outerloop: loop {
        base_len += 1;
        for pos in 0..base_len {
            let position_set: HashSet<char> = data
                .chars()
                .enumerate()
                // Find all the characters that are multiples of the position of the base and are
                // not question marks
                .filter_map(|(idx, c)| {
                    // We count indices 0-based, but the position means "every" pos characters
                    if (idx + pos) % base_len == 0 && c != '?' {
                        Some(c)
                    } else {
                        None
                    }
                })
                .collect();
            if position_set.len() > 1 {
                continue 'outerloop;
            }
        }
        break;
    }

    base_len as u64
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case("rgbrgbrgbr", 3)]
    #[case("?rv", 2)]
    #[case("o??v???y", 5)]
    #[case("??bg?v??", 4)]
    #[case("??b?????", 1)]
    #[case("???", 1)]
    fn test_base_len_for_line(#[case] input: &str, #[case] expected: u64) {
        assert_eq!(base_len_for_line(input), expected);
    }

    #[test]
    fn test_part2() {
        let input = "rro??
?g
?g???
??r?????
??g?
??
yy?v?o
???v
b?g??
?y??v?or
????r?o
??
?????
?r??v?r";
        assert_eq!(part2(input), 16);
    }
}
