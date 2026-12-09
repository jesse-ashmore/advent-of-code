use std::fmt::Display;

use crate::Trace::{Blocked, Damaged, Present};
use advent_of_code::Direction;
use advent_of_code::DirectionAxes;
use advent_of_code::Grid;
use itertools::Itertools;

advent_of_code::solution!(9);

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
struct Connection {
    connects: [DirectionAxes; 2],
    receives: [DirectionAxes; 2],
}

const VERT: Connection = Connection {
    connects: [DirectionAxes::Up, DirectionAxes::Down],
    receives: [DirectionAxes::Up, DirectionAxes::Down],
};
const HORIZ: Connection = Connection {
    connects: [DirectionAxes::Left, DirectionAxes::Right],
    receives: [DirectionAxes::Left, DirectionAxes::Right],
};
const TL: Connection = Connection {
    connects: [DirectionAxes::Down, DirectionAxes::Right],
    receives: [DirectionAxes::Up, DirectionAxes::Left],
};
const TR: Connection = Connection {
    connects: [DirectionAxes::Down, DirectionAxes::Left],
    receives: [DirectionAxes::Up, DirectionAxes::Right],
};
const BL: Connection = Connection {
    connects: [DirectionAxes::Up, DirectionAxes::Right],
    receives: [DirectionAxes::Down, DirectionAxes::Left],
};
const BR: Connection = Connection {
    connects: [DirectionAxes::Up, DirectionAxes::Left],
    receives: [DirectionAxes::Down, DirectionAxes::Right],
};

#[derive(Debug, PartialEq, Eq, Clone, Copy)]
enum Trace {
    Blocked(),
    Damaged(),
    Present(Connection),
}

impl From<char> for Trace {
    fn from(value: char) -> Self {
        match value {
            '#' => Blocked(),
            '.' => Damaged(),
            c => match c {
                '|' => Present(VERT),
                '-' => Present(HORIZ),
                'F' => Present(TL),
                '7' => Present(TR),
                'L' => Present(BL),
                'J' => Present(BR),
                _ => panic!("Unexpected motherboard element"),
            },
        }
    }
}

impl Display for Trace {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        let to_write = match self {
            Blocked() => "#",
            Damaged() => ".",
            Present(connection) => match *connection {
                VERT => "|",
                HORIZ => "-",
                TL => "F",
                TR => "7",
                BL => "L",
                BR => "J",
                _ => panic!("Unexpected connection in trace"),
            },
        };
        write!(f, "{}", to_write)
    }
}

pub fn solve(input: &str) -> (Option<u64>, Option<u64>) {
    let mut board = input
        .lines()
        .filter(|l| !l.is_empty())
        .map(|l| l.chars().map(Trace::from).collect_vec())
        .collect_vec();

    board.show_display();
    while let Some(repaired) = repair_pass(&board) {
        board = repaired;
        println!();
        board.show_display();
    }
    (None, None)
}

fn repair_pass(board: &Vec<Vec<Trace>>) -> Option<Vec<Vec<Trace>>> {
    let mut repaired = board.clone();

    let mut made_repair = false;
    'next_tract: for (pos, trace) in board.scan() {
        // Look at each position that can be repaired
        match trace {
            Damaged() => (),
            _ => {
                continue;
            }
        };
        // For the current slot, try to place a trace
        let mut emplace = None;
        for check in [HORIZ, VERT, TL, TR, BL, BR] {
            // If it fits, store it in Some
            let fits = check.connects.iter().all(|check_dir| {
                check_dir
                    .checked_step_usize(pos)
                    .and_then(|x| board.getxy_pos(x))
                    .is_some_and(|t| match t {
                        Blocked() => false, // Never connects.
                        Damaged() => true,  // Always connects.
                        Present(connection) => connection.receives.contains(check_dir),
                    })
            });
            if fits {
                if emplace.is_some() {
                    // More than one possible connection for this broken trace.
                    continue 'next_tract;
                }
                emplace = Some(check);
            }
        }
        // If you only find Some and no other, repair
        if let Some(apply) = emplace {
            *repaired.getxy_pos_mut(pos).unwrap() = Trace::Present(apply);
            made_repair = true;
        }
    }

    made_repair.then(|| repaired)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solve() {
        let result = solve(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, (Some(290521), None));
    }
}
