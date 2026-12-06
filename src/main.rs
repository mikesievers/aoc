#![warn(clippy::pedantic)]

#[cfg(feature = "day01")]
mod day01;

fn main() {
    println!("AOC 2026");

    #[cfg(feature = "day01")]
    day01::day01("input/day01_input.txt");
}
