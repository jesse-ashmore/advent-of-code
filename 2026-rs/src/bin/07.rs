use std::str::FromStr;

use itertools::Itertools;

use crate::Instruction::{Abs, Between, Rel};

advent_of_code::solution!(7);

pub fn solve(input: &str) -> (Option<String>, Option<String>) {
    let instructions = input.lines().map(Instruction::from).collect_vec();

    dbg!(instructions);
    (None, None)
}

#[derive(Debug, PartialEq, Eq, Hash)]
enum Instruction {
    Abs(String, (i32, i32)),
    Rel(String, (i32, i32), String),
    Between(String, String, String),
}

impl Instruction {
    fn from(s: &str) -> Instruction {
        match s.trim().split(" ").collect_vec()[..] {
            [name, "is", "at", coords] => Abs(name.to_string(), coords_to_pos(coords)),
            [name, "is", coords, "from", other] => {
                Rel(name.to_string(), coords_to_pos(coords), other.to_string())
            }
            [name, "is", "between", a, "and", b] => {
                Between(name.to_string(), a.to_string(), b.to_string())
            }
            _ => panic!("Unexpected pattern: {}", s),
        }
    }
}

fn coords_to_pos(coords: &str) -> (i32, i32) {
    let (x, y) = coords.split_once(",").expect("Failed to split on ','");

    (
        x.strip_prefix("+").unwrap_or_else(|| x).parse().unwrap(),
        y.strip_prefix("+").unwrap_or_else(|| y).parse().unwrap(),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solve() {
        let result = solve(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, (Some(String::from("10185,13797")), None));
    }
}
