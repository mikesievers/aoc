#![warn(clippy::pedantic)]

#[cfg(feature = "day01")]
mod day01;
#[cfg(feature = "day02")]
mod day02;
#[cfg(feature = "day03")]
mod day03;
#[cfg(feature = "day04")]
mod day04;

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
}
