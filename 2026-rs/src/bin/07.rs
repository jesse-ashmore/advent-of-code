use std::{
    collections::HashMap,
    ops::{Add, Mul},
};

use advent_of_code::Pos2D;
use itertools::Itertools;
use z3::{ast::Real, SatResult, Solver};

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
    // let mut locations = HashMap::new();

    // let shovel_pos = get_pos_for("SHOVEL", &instructions, &mut locations);

    let (shovel_x, shovel_y, x_x, x_y) = solve_for_answers(instructions);

    (
        Some(format!("{},{}", shovel_x.to_string(), shovel_y.to_string())),
        Some(format!("{},{}", x_x.to_string(), x_y.to_string())),
    )
}

/// Once again, pulling z3 snippets from reddit and struggling.
fn solve_for_answers(instructions: Vec<Instruction>) -> (z3::ast::Int, z3::ast::Int, z3::ast::Int, z3::ast::Int) {
    let solver = Solver::new();
    for inst in instructions {
        match inst.location {
            Location::Abs((x, y)) => {
                let x_c = Real::new_const(format!("{}_X", inst.name));
                let y_c = Real::new_const(format!("{}_Y", inst.name));
                solver.assert(x_c.eq(Real::from_rational_str(&x.to_string(), "1").unwrap()));
                solver.assert(y_c.eq(Real::from_rational_str(&y.to_string(), "1").unwrap()));
            }
            Location::Rel((x, y), other) => {
                let x_c = Real::new_const(format!("{}_X", inst.name));
                let y_c = Real::new_const(format!("{}_Y", inst.name));
                let x_o = Real::new_const(format!("{}_X", other));
                let y_o = Real::new_const(format!("{}_Y", other));
                solver
                    .assert(x_c.eq(x_o.add(Real::from_rational_str(&x.to_string(), "1").unwrap())));
                solver
                    .assert(y_c.eq(y_o.add(Real::from_rational_str(&y.to_string(), "1").unwrap())));
            }
            Location::Between(a, b) => {
                let x_c = Real::new_const(format!("{}_X", inst.name));
                let y_c = Real::new_const(format!("{}_Y", inst.name));
                let x_a = Real::new_const(format!("{}_X", a));
                let y_a = Real::new_const(format!("{}_Y", a));
                let x_b = Real::new_const(format!("{}_X", b));
                let y_b = Real::new_const(format!("{}_Y", b));

                let two = Real::from_rational(2, 1);
                solver.assert((x_c * &two).eq(&x_a + &x_b));
                solver.assert((y_c * &two).eq(&y_a + &y_b));
            }
        }
    }

    assert_eq!(solver.check(), SatResult::Sat);
    let model = solver.get_model().unwrap();

    let shovel_x = model
        .eval(&Real::new_const("SHOVEL_X").to_int(), true)
        .unwrap();
    let shovel_y = model
        .eval(&Real::new_const("SHOVEL_Y").to_int(), true)
        .unwrap();
    let x_x = model.eval(&Real::new_const("X_X").to_int(), true).unwrap();
    let x_y = model.eval(&Real::new_const("X_Y").to_int(), true).unwrap();
    (shovel_x, shovel_y, x_x, x_y)
}

#[deprecated = "Original part 1 solution"]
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
