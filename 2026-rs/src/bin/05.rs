use std::{
    collections::{HashSet, VecDeque},
    str::FromStr,
};

use itertools::Itertools;

advent_of_code::solution!(5);

#[derive(Debug, PartialEq, Eq, Hash)]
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

impl ToString for Button {
    fn to_string(&self) -> String {
        match &self {
            Button::Append(c) => format!("a{c}"),
            Button::Multiply(c) => format!("m{c}"),
            Button::DivideFloor(c) => format!("d{c}"),
            Button::Replace(a, b) => format!("r{a}{b}"),
            Button::Octal() => format!("o"),
            Button::Backspace() => format!("b"),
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
            Button::Octal() => format!("{:o}", number)
                .parse()
                .expect("Failed to convert to octal"),
            Button::Backspace() => {
                let s = number.to_string();
                let slice = s.get(..s.len() - 1).unwrap();
                if slice.is_empty() || slice.chars().next().unwrap() == '0' {
                    0
                } else {
                    slice.parse().unwrap()
                }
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

    let max_3 = explore(&buttons, Some(3));
    let all_possible = explore(&buttons, None);

    (Some(max_3.iter().sum()), Some(all_possible.iter().sum()))
}

fn explore(buttons: &[Button], max_presses: Option<usize>) -> HashSet<u64> {
    let mut queue = VecDeque::new();
    let mut seen = HashSet::new();
    for button in buttons {
        queue.push_back((button.apply(0), 1));
    }

    while let Some((display, presses)) = queue.pop_front() {
        if seen.contains(&display) {
            continue;
        }
        seen.insert(display);

        if max_presses.is_some_and(|m| presses == m) {
            continue;
        }

        for button in buttons {
            let mut new_display = button.apply(display);
            if new_display >= 10000 {
                new_display = display;
            }
            queue.push_back((new_display, presses + 1));
        }
    }

    seen
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solve() {
        let result = solve(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, (Some(4268), Some(35332647)));
    }

    #[test]
    fn test_octal() {
        assert_eq!(Button::Octal().apply(9), 11);
        assert_eq!(Button::Octal().apply(123), 173);
    }
}
