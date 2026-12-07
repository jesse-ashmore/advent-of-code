use std::collections::HashMap;

use advent_of_code::Pos2D;
use itertools::Itertools;

advent_of_code::solution!(7);

#[derive(Debug, PartialEq, Eq, Hash, Clone)]
enum Location {
    Abs((i32, i32)),
    Rel((i32, i32), String),
    Between(String, String),
}

#[derive(Debug, PartialEq, Eq, Hash, Clone)]
struct Instruction {
    name: String,
    location: Location,
}

impl Instruction {
    fn from(s: &str) -> Instruction {
        let parts = s.trim().split(" ").collect_vec();
        let location = match parts[..] {
            [_, "is", "at", coords] => Location::Abs(coords_to_pos(coords)),
            [_, "is", coords, "from", other] => {
                Location::Rel(coords_to_pos(coords), other.to_string())
            }
            [_, "is", "between", a, "and", b] => Location::Between(a.to_string(), b.to_string()),
            _ => panic!("Unexpected pattern: {}", s),
        };

        Instruction {
            name: parts[0].to_string(),
            location,
        }
    }
}

pub fn solve(input: &str) -> (Option<String>, Option<String>) {
    let instructions = input.lines().map(Instruction::from).collect_vec();

    // Location cache (DP).
    let mut locations = HashMap::new();

    let shovel_pos = get_pos_for("SHOVEL", &instructions, &mut locations);

    (Some(format!("{},{}", shovel_pos.0, shovel_pos.1)), None)
}

fn get_pos_for<'a>(
    name: &'a str,
    instructions: &'a [Instruction],
    locations: &mut HashMap<&'a str, (i32, i32)>,
) -> (i32, i32) {
    if let Some(cached) = locations.get(name) {
        return *cached;
    }

    let target = instructions
        .iter()
        .find(|inst| inst.name == name)
        .expect(&format!("Could not find instruction with name '{}'.", name));

    let pos = match &target.location {
        Location::Abs(pos) => *pos,
        Location::Rel(offset, other) => get_pos_for(other, instructions, locations).add(&offset),
        Location::Between(a, b) => {
            let a_pos = get_pos_for(&a, instructions, locations);
            let b_pos = get_pos_for(&b, instructions, locations);
            (
                a_pos.0.min(b_pos.0) + (a_pos.0.abs_diff(b_pos.0) / 2) as i32,
                a_pos.1.min(b_pos.1) + (a_pos.1.abs_diff(b_pos.1) / 2) as i32,
            )
        }
    };

    locations.insert(name, pos);
    pos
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
