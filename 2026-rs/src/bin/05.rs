use std::{
    collections::{HashSet, VecDeque},
    str::FromStr,
};

use itertools::Itertools;

advent_of_code::solution!(5);

#[derive(Debug, PartialEq, Eq, Hash)]
enum Button {
    Append(u32),
    Multiply(u32),
    DivideFloor(u32),
    Replace(char, String),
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
            [c] => Ok(Self::Append(c.to_digit(10).unwrap())),
            ['*', c] => Ok(Self::Multiply(c.to_digit(10).unwrap())),
            ['/', c] => Ok(Self::DivideFloor(c.to_digit(10).unwrap())),
            [a, '-', '>', b] => Ok(Self::Replace(*a, b.to_string())),
            _ => Err(ParseButtonErr),
        }
    }
}

impl Button {
    fn apply(&self, number: u32) -> u32 {
        match self {
            Button::Append(c) => (number * 10) + c,
            Button::Multiply(c) => number * c,
            Button::DivideFloor(c) => number / c,
            Button::Replace(a, b) => number.to_string().replace(*a, b).parse().unwrap(),
            Button::Octal() => format!("{:o}", number)
                .parse()
                .expect("Failed to convert to octal"),
            Button::Backspace() => number / 10,
        }
    }
}

pub fn solve(input: &str) -> (Option<u32>, Option<u32>) {
    let buttons = input
        .lines()
        .next()
        .unwrap()
        .split(" ")
        .map(Button::from_str)
        .map(|b| b.unwrap())
        .collect_vec();

    let three_presses = explore(&buttons, Some(3));
    let all_possible = explore(&buttons, None);

    (
        Some(three_presses.iter().sum()),
        Some(all_possible.iter().sum()),
    )
}

fn explore(buttons: &[Button], max_presses: Option<usize>) -> HashSet<u32> {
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
