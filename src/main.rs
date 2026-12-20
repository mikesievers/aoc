#![warn(clippy::pedantic)]

#[cfg(feature = "day01")]
mod day01;
#[cfg(feature = "day02")]
mod day02;
#[cfg(feature = "day03")]
mod day03;
#[cfg(feature = "day04")]
mod day04;
#[cfg(feature = "day05")]
mod day05;
#[cfg(feature = "day06")]
mod day06;

// Prevent unused import warnings
#[cfg(test)]
use rstest as _;

fn main() {
    println!("AOC 2026");

    #[cfg(feature = "day01")]
    day01::day01("input/day01_input.txt");

    #[cfg(feature = "day02")]
    day02::day02("input/day02_input.txt");

    #[cfg(feature = "day03")]
    day03::day03("input/day03_input.txt");

    #[cfg(feature = "day04")]
    day04::day04("input/day04_input.txt");

    #[cfg(feature = "day05")]
    day05::day05("input/day05_input.txt");

    #[cfg(feature = "day06")]
    day06::day06("input/day06_input.txt");
}
