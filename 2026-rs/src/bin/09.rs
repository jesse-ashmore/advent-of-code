use std::collections::HashSet;
use std::collections::VecDeque;
use std::fmt::Display;

use crate::Trace::{Blocked, Damaged, Present};
use advent_of_code::Direction;
use advent_of_code::DirectionAxes;
use advent_of_code::Grid;
use itertools::Itertools;

advent_of_code::solution!(9);

#[derive(Debug, PartialEq, Eq, Clone, Copy, Hash)]
struct Connection {
    connects: [DirectionAxes; 2],
    receives: [DirectionAxes; 2],
    mask: u8,
    cost: u64,
}

impl Connection {
    fn from_mask(mask: u8) -> impl Iterator<Item = &'static Connection> {
        CONNECTIONS.iter().filter(move |c| mask & c.mask != 0)
    }

    fn cost_at(&self, (x, y): (usize, usize)) -> u64 {
        (1 + y + (x * 1000)) as u64 * self.cost
    }
}

const VERT: Connection = Connection {
    connects: [DirectionAxes::Up, DirectionAxes::Down],
    receives: [DirectionAxes::Up, DirectionAxes::Down],
    mask: 1 << 0,
    cost: 2,
};
const HORIZ: Connection = Connection {
    connects: [DirectionAxes::Left, DirectionAxes::Right],
    receives: [DirectionAxes::Left, DirectionAxes::Right],
    mask: 1 << 1,
    cost: 3,
};
const TL: Connection = Connection {
    connects: [DirectionAxes::Down, DirectionAxes::Right],
    receives: [DirectionAxes::Up, DirectionAxes::Left],
    mask: 1 << 2,
    cost: 5,
};
const TR: Connection = Connection {
    connects: [DirectionAxes::Down, DirectionAxes::Left],
    receives: [DirectionAxes::Up, DirectionAxes::Right],
    mask: 1 << 3,
    cost: 7,
};
const BL: Connection = Connection {
    connects: [DirectionAxes::Up, DirectionAxes::Right],
    receives: [DirectionAxes::Down, DirectionAxes::Left],
    mask: 1 << 4,
    cost: 11,
};
const BR: Connection = Connection {
    connects: [DirectionAxes::Up, DirectionAxes::Left],
    receives: [DirectionAxes::Down, DirectionAxes::Right],
    mask: 1 << 5,
    cost: 13,
};

const CONNECTIONS: [Connection; 6] = [VERT, HORIZ, TL, TR, BL, BR];

#[derive(Debug, Clone, Copy)]
enum Trace {
    Blocked(),
    Damaged(u8),
    Present(Connection),
}

impl From<char> for Trace {
    fn from(value: char) -> Self {
        match value {
            '#' => Blocked(),
            '.' => Damaged(CONNECTIONS.iter().map(|c| c.mask).sum()),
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
            Damaged(_) => ".",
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

    // board.show_display();
    while let Some(repaired) = repair_pass(&board) {
        board = repaired;
        // println!();
        // board.show_display();
    }

    let time_to_print = board
        .scan()
        .map(|(pos, trace)| match trace {
            Present(connection) => connection.cost_at(pos),
            _ => 0,
        })
        .sum();
    (Some(time_to_print), None)
}

fn close_loop(board: &Vec<Vec<Trace>>) {
    let start = board
        .scan()
        .find(|(_, t)| matches!(t, Trace::Present(_)))
        .unwrap();

    let must_visit = board
        .scan()
        .filter(|(_, t)| match t {
            Blocked() => false,
            _ => true,
        })
        .count();

    let mut queue: VecDeque<(((usize, usize), &Trace), u64, HashSet<(usize, usize)>)> =
        VecDeque::new();



    match start.1 {
        Present(c) => {
            // c.connects.iter().map(|d| {
            //     d.checked_step_usize(start.0)
            //         .and_then(|p| board.getxy_pos(p))
            // });
        }
        _ => panic!("Unexpected trace"),
    };

    queue.push_back((
        start,
        match start.1 {
            Present(c) => c.cost_at(start.0),
            _ => panic!("Unexpected trace"),
        },
        HashSet::from([start.0]),
    ));

    while let Some(((at, trace), total, visited)) = queue.pop_front() {
        let connection = match trace {
            Blocked() => panic!("Stepped onto blocked trace"),
            Damaged(o) => Connection::from_mask(*o),
            Present(connection) => {
                    // Look at each connecting position
    // If it's a trace, move there in the queue
    // If it's not a trace, add each potential option to the queue
    // Track what has been seen in this branch
                connection.connects.iter().filter_map(|d| d.checked_step_usize(at).and_then(|p| board.getxy_pos(p)).map(|p|)).for_each(|(next_pos, trace)|);
            }
        };

        // for check_dir in connection.connects {
        //     check_dir.checked_step_usize(from)
        // }
    }
}

fn repair_pass(board: &Vec<Vec<Trace>>) -> Option<Vec<Vec<Trace>>> {
    let mut repaired = board.clone();

    let mut made_repair = false;
    for (pos, trace) in board.scan() {
        let options = match trace {
            Damaged(options) => Connection::from_mask(*options).collect_vec(),
            _ => {
                continue;
            }
        };

        // Eliminate any repairs that are not possible from a given position
        let options = options
            .iter()
            .filter(|option| {
                // TODO(optimization): track within an option if we're only matching a trace and store
                // it now instead of filtering again later.
                option.connects.iter().all(|check_dir| {
                    check_dir
                        .checked_step_usize(pos)
                        .and_then(|x| board.getxy_pos(x))
                        .is_some_and(|t| match t {
                            Blocked() => false, // Never connects.
                            Damaged(_) => true, // Always connects.
                            // Only connects if the trace can receives it.
                            Present(connection) => connection.receives.contains(check_dir),
                        })
                })
            })
            .collect_vec();

        // If there is only one left, repair it
        if options.len() == 1 {
            *repaired.getxy_pos_mut(pos).unwrap() = Trace::Present(**options[0]);
            made_repair = true;
            continue;
        }

        // If there are multiple repairs, but only one which matches a trace on either side, repair it
        let options_that_connect_to_existing_traces = options
            .iter()
            .filter(|option| {
                option.connects.iter().all(|check_dir| {
                    check_dir
                        .checked_step_usize(pos)
                        .and_then(|x| board.getxy_pos(x))
                        .is_some_and(|t| match t {
                            Present(connection) => connection.receives.contains(check_dir),
                            _ => false,
                        })
                })
            })
            .collect_vec();

        if options_that_connect_to_existing_traces.len() == 1 {
            *repaired.getxy_pos_mut(pos).unwrap() =
                Trace::Present(***options_that_connect_to_existing_traces[0]);
            made_repair = true;
            continue;
        }

        // Write back the remaining options that we didn't eliminate in this pass.
        *repaired.getxy_pos_mut(pos).unwrap() =
            Trace::Damaged(options.iter().map(|c| c.mask).sum());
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
