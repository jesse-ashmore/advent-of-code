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
    'repairs: for (pos, trace) in board.scan() {
        // Look at each position that can be repaired
        match trace {
            Damaged() => (),
            _ => {
                continue;
            }
        };
        // Check what directions are valid into this one
        // i.e. for each surrounding position check that it is in the grid
        // and that it can receive the direction we're looking from (looking right = receives right = connects left)
        // Make that repair if exactly two directions are valid (match to the trace based on connections)
        let mut adj_traces = Vec::new();
        let mut adj_damaged = Vec::new();
        for neighbour in board.neighbours_axis(pos) {
            match neighbour.2 {
                Blocked() => continue,
                Damaged() => adj_damaged.push(neighbour.0),
                Present(connection) => {
                    if connection.receives.contains(&neighbour.0) {
                        adj_traces.push(neighbour.0);
                    }
                }
            }
        }

        let check_connections = if adj_traces.len() == 2 {
            Some(adj_traces)
        } else if adj_damaged.len() == 2 {
            Some(adj_damaged)
        } else {
            None
        };
        if let Some(check) = check_connections {
            // TODO(optimization): use a nested dict/map of [0] then [1] — can compute that in the loop too.
            let connection = match check[..] {
                [DirectionAxes::Up, DirectionAxes::Down] => VERT,
                [DirectionAxes::Left, DirectionAxes::Right] => HORIZ,
                [DirectionAxes::Down, DirectionAxes::Right] => TL,
                [DirectionAxes::Down, DirectionAxes::Left] => TR,
                [DirectionAxes::Up, DirectionAxes::Right] => BL,
                [DirectionAxes::Up, DirectionAxes::Left] => BR,
                _ => panic!("Unexpected connection options"),
            };

            *repaired.getxy_pos_mut(pos).unwrap() = Trace::Present(connection);
            if !made_repair {
                made_repair = true;
            }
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
