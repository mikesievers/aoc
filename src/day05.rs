#![cfg(feature = "day05")]

use itertools::Itertools;
use itertools::repeat_n;

use nom::{
    IResult, Parser,
    branch::alt,
    bytes::complete::tag,
    character::complete::{anychar, digit1, space1},
    multi::separated_list1,
};

use std::{collections::HashSet, fs::read_to_string};

#[derive(Debug, PartialEq)]
enum Cmd {
    Digit(char),
    Mul(i64),
    Div(i64),
    Repl { from: char, to: char },
    Oct,
    Bksp,
}

struct Microwave {
    state: String,
}

impl Microwave {
    pub fn new(state: String) -> Self {
        Microwave { state }
    }

    pub fn apply(&mut self, cmd: &Cmd) {
        match *cmd {
            Cmd::Digit(d) => match self.state.as_str() {
                "0" => {
                    self.state = d.to_string();
                }
                _ => {
                    self.state.push(d);
                }
            },
            Cmd::Mul(n) => self.state = (self.state_as_i64() * n).to_string(),
            Cmd::Div(n) => self.state = (self.state_as_i64() / n).to_string(),
            Cmd::Repl { from, to } => {
                self.state = self.state.replace(from, &to.to_string());
            }
            Cmd::Oct => self.state = format!("{:o}", self.state_as_i64()),
            Cmd::Bksp => {
                if self.state.len() == 1 {
                    self.state = "0".to_string();
                } else {
                    self.state.pop();
                }
            }
        }
    }

    pub fn apply_part2(&mut self, cmd: &Cmd) {
        match *cmd {
            Cmd::Digit(d) => match self.state.as_str() {
                "0" => {
                    self.state = d.to_string();
                }
                _ => {
                    if self.state.len() < 4 {
                        self.state.push(d);
                    }
                }
            },
            Cmd::Mul(n) => {
                let new_val = (self.state_as_i64() * n).to_string();
                if new_val.len() <= 4 {
                    self.state = new_val;
                }
            }
            Cmd::Div(n) => {
                let new_val = (self.state_as_i64() / n).to_string();
                if new_val.len() <= 4 {
                    self.state = new_val;
                }
            }
            Cmd::Repl { from, to } => {
                self.state = self.state.replace(from, &to.to_string());
            }
            Cmd::Oct => {
                let new_val = format!("{:o}", self.state_as_i64());
                if new_val.len() <= 4 {
                    self.state = new_val;
                }
            }
            Cmd::Bksp => {
                if self.state.len() == 1 {
                    self.state = "0".to_string();
                } else {
                    self.state.pop();
                }
            }
        }
    }

    fn state_as_i64(&self) -> i64 {
        self.state
            .parse::<i64>()
            .expect("Could not parse state as i64")
    }

    fn state_as_u64(&self) -> u64 {
        self.state
            .parse::<u64>()
            .expect("Could not parse state as u64")
    }
}

pub fn day05(path: &str) {
    println!("Day 05");
    let input = read_to_string(path).expect("Coult not read input file.");
    println!(" part1: {}", part1(&input));
    println!(" part2: {}", part2(&input));
}

fn part1(input: &str) -> u64 {
    let (_, cmds) = parse(input).expect("Could not parse commands");

    let mut values: HashSet<u64> = HashSet::new();

    for k in 1..=3 {
        for cmds_perm in repeat_n(cmds.iter(), k).multi_cartesian_product() {
            let mut microwave = Microwave::new("0".to_owned());
            for cmd in cmds_perm {
                microwave.apply(cmd);
            }
            values.insert(microwave.state_as_u64());
        }
    }

    values.iter().sum()
}

fn part2(input: &str) -> u64 {
    let (_, cmds) = parse(input).expect("Could not parse commands");

    let mut values: HashSet<u64> = HashSet::new();

    for k in 1..=9 {
        for cmds_perm in repeat_n(cmds.iter(), k).multi_cartesian_product() {
            let mut microwave = Microwave::new("0".to_owned());
            for cmd in cmds_perm {
                microwave.apply_part2(cmd);
            }
            values.insert(microwave.state_as_u64());
        }
    }

    values.iter().sum()
}

fn parse(input: &str) -> IResult<&str, Vec<Cmd>> {
    separated_list1(
        space1,
        alt((
            parse_digit,
            parse_mul,
            parse_div,
            parse_repl,
            parse_oct,
            parse_bksp,
        )),
    )
    .parse(input)
}

fn parse_digit(input: &str) -> IResult<&str, Cmd> {
    // let (rest, digit) = delimited(tag("["), one_of('0'..'9'), tag("]")).parse(input)?;
    let (rest, (_, digits, _)) = (tag("["), digit1, tag("]")).parse(input)?;

    Ok((rest, Cmd::Digit(digits.chars().next().unwrap())))
}

fn parse_mul(input: &str) -> IResult<&str, Cmd> {
    let (rest, (_, digits, _)) = (tag("[*"), digit1, tag("]")).parse(input)?;
    Ok((rest, Cmd::Mul(digits.parse::<i64>().unwrap())))
}

fn parse_div(input: &str) -> IResult<&str, Cmd> {
    let (rest, (_, digits, _)) = (tag("[/"), digit1, tag("]")).parse(input)?;
    Ok((rest, Cmd::Div(digits.parse::<i64>().unwrap())))
}

fn parse_repl(input: &str) -> IResult<&str, Cmd> {
    let (rest, (_, from, _, to, _)) =
        (tag("["), anychar, tag("->"), anychar, tag("]")).parse(input)?;
    Ok((rest, Cmd::Repl { from, to }))
}

fn parse_oct(input: &str) -> IResult<&str, Cmd> {
    let (rest, _) = tag("[oct]").parse(input)?;
    Ok((rest, Cmd::Oct))
}

fn parse_bksp(input: &str) -> IResult<&str, Cmd> {
    let (rest, _) = tag("[bksp]").parse(input)?;
    Ok((rest, Cmd::Bksp))
}

#[cfg(test)]
mod tests {
    use super::*;
    use rstest::rstest;

    #[rstest]
    #[case::digit_1("0", Cmd::Digit('3'), "3")]
    #[case::digit_2("4", Cmd::Digit('2'), "42")]
    #[case::mul("4", Cmd::Mul(7), "28")]
    #[case::div("100", Cmd::Div(4), "25")]
    #[case::repl("182838", Cmd::Repl{from: '8',to: '4'}, "142434")]
    #[case::oct("123", Cmd::Oct, "173")]
    #[case::bksp_1("123", Cmd::Bksp, "12")]
    #[case::bksp_2("3", Cmd::Bksp, "0")]
    fn test_microwave(#[case] state: &str, #[case] cmd: Cmd, #[case] expected: &str) {
        let mut microwave = Microwave::new(state.to_owned());
        microwave.apply(&cmd);
        assert_eq!(microwave.current_state(), expected);
    }

    #[rstest]
    #[case("[9]", ("", Cmd::Digit('9')))]
    fn test_parse_digit(#[case] input: &str, #[case] expected: (&str, Cmd)) {
        assert_eq!(parse_digit(input).unwrap(), expected);
    }

    #[test]
    fn test_parse_mul() {
        assert_eq!(parse_mul("[*9]").unwrap().1, Cmd::Mul(9));
    }

    #[test]
    fn test_parse_oct() {
        assert_eq!(parse_oct("[oct]").unwrap().1, Cmd::Oct);
    }

    #[test]
    fn test_parse_bksp() {
        assert_eq!(parse_bksp("[bksp]").unwrap().1, Cmd::Bksp);
    }

    #[test]
    fn test_parse_repl() {
        assert_eq!(
            parse_repl("[1->9]").unwrap().1,
            Cmd::Repl { from: '1', to: '9' }
        );
    }

    #[test]
    fn test_parse() {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        let expected = vec![
            Cmd::Digit('9'),
            Cmd::Mul(9),
            Cmd::Div(2),
            Cmd::Repl { from: '1', to: '9' },
            Cmd::Oct,
            Cmd::Bksp,
        ];
        assert_eq!(parse(input).unwrap().1, expected);
    }

    #[test]
    fn test_part1() {
        let input = "[9] [*9] [/2] [1->9] [oct] [bksp]";
        assert_eq!(part1(input), 4268);
    }
}
