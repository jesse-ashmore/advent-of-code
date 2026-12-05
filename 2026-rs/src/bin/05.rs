use std::{io::Error, str::FromStr};

use itertools::Itertools;

use crate::Button::{Append, Backspace, DivideFloor, Multiply, Octal, Replace};

advent_of_code::solution!(5);

#[derive(Debug, PartialEq, Eq)]
enum Button {
    Append(char),
    Multiply(char),
    DivideFloor(char),
    Replace(char, char),
    Octal(),
    Backspace(),
}

#[derive(Debug, PartialEq, Eq)]
struct ParseButtonErr;
impl FromStr for Button {
    type Err = ParseButtonErr;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        let inner = s
            .strip_prefix('[')
            .and_then(|rest| rest.strip_suffix(']'))
            .ok_or(ParseButtonErr)?;

        match inner {
            "oct" => return Ok(Self::Octal()),
            "bksp" => return Ok(Self::Backspace()),
            _ => {}
        }

        let chars: Vec<char> = inner.chars().collect();

        // Slice patterns give you the length checks for free — no panics.
        match chars.as_slice() {
            [c] => Ok(Self::Append(*c)),
            ['*', c] => Ok(Self::Multiply(*c)),
            ['/', c] => Ok(Self::DivideFloor(*c)),
            [a, '-', '>', b] => Ok(Self::Replace(*a, *b)),
            _ => Err(ParseButtonErr),
        }
    }
}

impl Button {
    fn apply(&self, number: u64) -> u64 {
        match self {
            Button::Append(c) => {
                if number == 0 {
                    c.to_digit(10).unwrap() as u64
                } else {
                    (number.to_string() + &c.to_string()).parse().unwrap()
                }
            }
            Button::Multiply(c) => number * c.to_digit(10).unwrap() as u64,
            Button::DivideFloor(c) => number / c.to_digit(10).unwrap() as u64,
            Button::Replace(a, b) => number
                .to_string()
                .replace(*a, &b.to_string())
                .parse()
                .unwrap(),
            Button::Octal() => {
                u64::from_str_radix(&number.to_string(), 8).expect("Failed to convert to octal")
            }
            Button::Backspace() => {
                let s = number.to_string();
                s.get(..s.len() - 1)
                    .map_or(0, |s| s.parse::<u64>().unwrap())
            }
        }
    }
}

pub fn solve(input: &str) -> (Option<u64>, Option<u64>) {
    let buttons = input
        .lines()
        .next()
        .unwrap()
        .split(" ")
        .map(Button::from_str)
        .map(|b| b.unwrap())
        .collect_vec();

    // BFS exploration with cost (1 per press, max 3)
    // P2 likely will ask for larger number, or fewest presses to produce some value
    // So we will probably want to track seen states (display => pressed)

    (None, None)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solve() {
        let result = solve(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, (None, None));
    }
}
