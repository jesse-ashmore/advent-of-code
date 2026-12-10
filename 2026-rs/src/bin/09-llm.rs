use std::collections::HashSet;
use std::collections::VecDeque;
use std::fmt::Display;
use std::hash::Hash;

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
    receives: [DirectionAxes::Down, DirectionAxes::Up],
    mask: 1 << 0,
    cost: 2,
};
const HORIZ: Connection = Connection {
    connects: [DirectionAxes::Left, DirectionAxes::Right],
    receives: [DirectionAxes::Right, DirectionAxes::Left],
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

#[derive(Debug, Clone, Copy)]
enum Rules {
    /// Part 1: a shape must fit the neighbours it connects to.
    Deduce,
    /// Part 2: the traces must also form one loop through every open tile.
    SingleLoop { open_tiles: usize },
}

pub fn solve(input: &str) -> (Option<u64>, Option<u64>) {
    let mut board = input
        .lines()
        .filter(|l| !l.is_empty())
        .map(|l| l.chars().map(Trace::from).collect_vec())
        .collect_vec();

    // board.show_display();
    let open_tiles = board
        .scan()
        .filter(|(_, t)| !matches!(t, Blocked()))
        .count();
    while let Some(repaired) = repair_pass(&board, Rules::Deduce) {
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

    let loop_rules = Rules::SingleLoop { open_tiles };
    while let Some(repaired) = repair_pass(&board, loop_rules) {
        board = repaired;
    }

    let circuit_cost = board
        .scan()
        .map(|(pos, trace)| match trace {
            Present(connection) => connection.cost_at(pos),
            _ => 0,
        })
        .sum();
    (Some(time_to_print), Some(circuit_cost))
}

/// Whether `shape` at `at` connects to every neighbour that must connect back to `at`.
fn placement_is_viable(board: &Vec<Vec<Trace>>, at: (usize, usize), option: &Connection) -> bool {
    for (check_dir, _, trace) in board.neighbours_axis(at) {
        let must_connect_back = match trace {
            Present(c) => c.receives.contains(&check_dir),
            Damaged(o) => Connection::from_mask(*o).all(|c| c.receives.contains(&check_dir)),
            Blocked() => false,
        };
        if must_connect_back && !option.connects.contains(&check_dir) {
            return false;
        }
    }
    true
}

/// Whether every direction `connection` connects to at `pos` can be accepted by the tile in that direction.
fn fits(board: &Vec<Vec<Trace>>, pos: (usize, usize), connection: &Connection) -> bool {
    connection.connects.iter().all(|check_dir| {
        check_dir
            .checked_step_usize(pos)
            .and_then(|x| board.getxy_pos(x))
            .is_some_and(|t| match t {
                Blocked() => false, // Never connects.
                Damaged(o) => Connection::from_mask(*o).any(|c| c.receives.contains(check_dir)),
                // Only connects if the trace can receives it.
                Present(connection) => connection.receives.contains(check_dir),
            })
    })
}

/// Whether placing `shape` at `pos` would close a loop that leaves some open tiles outside it. This
/// happens when `shape` joins both ends of one run of traces, or joins one end of a run to the damaged
/// tile that the other end points at.
fn forces_immediate_loop(
    board: &Vec<Vec<Trace>>,
    pos: (usize, usize),
    shape: &Connection,
    open_tiles: usize,
) -> bool {
    let mut traces = vec![];
    let mut damaged = vec![];
    for dir in shape.connects {
        let Some(next) = dir.checked_step_usize(pos) else {
            return false;
        };
        match board.getxy_pos(next) {
            Some(Present(c)) if c.receives.contains(&dir) => traces.push((next, dir)),
            Some(Damaged(_)) => damaged.push(next),
            _ => return false,
        }
    }
    // The run is walked from its first trace; `target` is where it must end for the loop to close.
    let ((mut at, mut moved), target, tiles_outside_run) = match (&traces[..], &damaged[..]) {
        ([start, _], []) => (*start, pos, 1),
        ([start], [end]) => (*start, *end, 2),
        _ => return false,
    };

    let mut run_len = 0;
    loop {
        let Some(Present(c)) = board.getxy_pos(at) else {
            return false;
        };
        let next_dir = if c.receives[0] == moved {
            c.connects[1]
        } else if c.receives[1] == moved {
            c.connects[0]
        } else {
            return false;
        };
        run_len += 1;
        let Some(next) = next_dir.checked_step_usize(at) else {
            return false;
        };
        match board.getxy_pos(next) {
            Some(Present(n)) if n.receives.contains(&next_dir) => {
                at = next;
                moved = next_dir;
            }
            // Run ends here. The loop is only acceptable if it covers every open tile.
            _ => return next == target && run_len + tiles_outside_run < open_tiles,
        }
    }
}

fn repair_pass(board: &Vec<Vec<Trace>>, rules: Rules) -> Option<Vec<Vec<Trace>>> {
    let mut repaired = board.clone();

    let mut made_repair = false;
    for (pos, trace) in board.scan() {
        let options = match trace {
            Damaged(options) => *options,
            _ => {
                continue;
            }
        };

        // Eliminate any repairs that are not possible from a given position
        let eliminated = Connection::from_mask(options)
            .filter(|option| {
                if !fits(board, pos, option) {
                    return false;
                }
                match rules {
                    Rules::Deduce => true,
                    Rules::SingleLoop { open_tiles } => {
                        placement_is_viable(board, pos, option)
                            && !forces_immediate_loop(board, pos, option, open_tiles)
                    }
                }
            })
            .collect_vec();

        // If there is only one left, repair it
        if eliminated.len() == 1 {
            *repaired.getxy_pos_mut(pos).unwrap() = Trace::Present(*eliminated[0]);
            made_repair = true;
            continue;
        }

        // If there are multiple repairs, but only one which matches a trace on either side, repair it
        let options_that_connect_to_existing_traces = eliminated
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
                Trace::Present(**options_that_connect_to_existing_traces[0]);
            made_repair = true;
            continue;
        }

        // Write back the remaining options that we didn't eliminate in this pass.
        let new_options = eliminated.iter().map(|c| c.mask).sum();
        if options != new_options {
            *repaired.getxy_pos_mut(pos).unwrap() = Trace::Damaged(new_options);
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
        assert_eq!(result, (Some(290521), Some(2663193)));
    }
}
