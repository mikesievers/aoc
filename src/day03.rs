#![cfg(feature = "day03")]

use std::{collections::HashSet, fs::read_to_string};

struct Forest {
    trees: HashSet<(i64, i64)>,
    width: i64,
}

impl Forest {
    pub fn from(input: &str) -> Self {
        let width = input.lines().nth(0).unwrap_or("").len() as i64;
        let trees = input
            .lines()
            .enumerate()
            .flat_map(|(line_no, line)| {
                line.chars()
                    .enumerate()
                    .filter_map(move |(col_no, c)| match c {
                        '#' => Some((line_no as i64, col_no as i64)),
                        _ => None,
                    })
            })
            .collect();

        Forest { trees, width }
    }

    fn square_count(&self) -> u64 {
        // For every tree, check whether there are trees to the right and if yes, whether there are
        // trees below with the same distance

        // Helper: for a given coordinate and delta, find whether all 4 trees are in the forest
        self.trees
            .iter()
            .map(|(line, col)| {
                let mut squares_found = 0;
                for delta in 1..(self.width - col) {
                    if self.trees.contains(&(*line, *col + delta))
                        && self.trees.contains(&(*line + delta, *col + delta))
                        && self.trees.contains(&(*line + delta, *col))
                    {
                        squares_found += 1;
                    }
                }
                squares_found
            })
            .sum()
    }

    fn rot_square_count(&self) -> u64 {
        // For every tree, check whether there are trees to the right and if yes, whether there are
        // trees below with the same distance

        // Helper: for a given coordinate and delta, find whether all 4 trees are in the forest
        self.trees
            .iter()
            .map(|(line, col)| {
                let mut squares_found = 0;
                for delta_x in 1..(self.width - col) {
                    for delta_y in 0..(self.width - line) {
                        if self.trees.contains(&(*line + delta_y, *col + delta_x))
                            && self
                                .trees
                                .contains(&(*line + delta_x + delta_y, *col + delta_x - delta_y))
                            && self.trees.contains(&(*line + delta_x, *col - delta_y))
                        {
                            squares_found += 1;
                        }
                    }
                }
                squares_found
            })
            .sum()
    }
}

pub fn day03(path: &str) {
    println!("Day 03");
    let input = read_to_string(path).expect("Could not read input");
    println!(" part1: {}", part1(&input));
    println!(" part2: {}", part2(&input));
}

fn part1(input: &str) -> u64 {
    let forest = Forest::from(input);
    forest.square_count()
}

fn part2(input: &str) -> u64 {
    let forest = Forest::from(input);
    forest.rot_square_count()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_part1() {
        let trees = "#####
#####
#####
#####
#####";

        println!("{trees}");
        assert_eq!(part1(trees), 30);
    }

    #[test]
    fn test_part2_one() {
        let trees = ".#...
....#
.....
#....
...#.";
        println!("{trees}");
        assert_eq!(part2(trees), 1);
    }

    #[test]
    fn test_part2() {
        let trees = "#######
#######
#######
#######
#######
#######
#######";

        println!("{trees}");
        assert_eq!(part2(trees), 196);
    }

    #[test]
    fn test_forest() {
        let trees = "##
##";
        let forest = Forest::from(trees);
        assert_eq!(forest.square_count(), 1);
    }
}
