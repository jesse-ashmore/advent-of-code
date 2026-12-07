use std::str::FromStr;

use itertools::Itertools;

use crate::Instruction::Abs;

advent_of_code::solution!(7);

pub fn solve(input: &str) -> (Option<u64>, Option<u64>) {
    (None, None)
}

enum Instruction {
    Abs(String, (i32, i32)),
    Rel(String, (i32, i32), String),
    Between(String, String, String),
}

#[derive(Debug, PartialEq, Eq)]
struct ParseInstError;

impl FromStr for Instruction {
    type Err = ParseInstError;

    fn from_str(s: &str) -> Result<Self, Self::Err> {
        match s.trim().split(" ").collect_vec() {
            [name, 'is', 'at', coords] => Ok(Abs(name.to_string(), (coords.split_once(",").map(|v| v.parse().unwrap())))),
        }
    }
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
