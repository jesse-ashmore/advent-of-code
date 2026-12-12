use std::collections::{HashMap, VecDeque};

use advent_of_code::{Direction, DirectionAxes, Grid};
use itertools::Itertools;

advent_of_code::solution!(12);

#[derive(Debug)]
struct Room {
    mundane: Vec<Vec<bool>>,
    recursive: Vec<Vec<char>>,
    doors: [(DirectionAxes, (usize, usize)); 4],
    distances: Vec<(DirectionAxes, DirectionAxes, usize)>,
}

impl Room {
    fn from_block(block: &str) -> (char, Room) {
        let parts = block.split("\n\n").collect_vec();

        let name = parts[0]
            .lines()
            .next()
            .unwrap()
            .trim()
            .strip_prefix("Room \"")
            .and_then(|rem| rem.strip_suffix("\":"))
            .expect("Failed to parse name")
            .chars()
            .next()
            .unwrap();

        let mut recursive = Vec::new();
        for line in parts[1].lines() {
            let mut row = Vec::new();
            for c in line.chars() {
                row.push(c);
            }
            recursive.push(row);
        }

        let mut mundane = Vec::new();
        for line in parts[2].lines() {
            let mut row = Vec::new();
            for c in line.chars() {
                row.push(c == '#');
            }
            mundane.push(row);
        }

        let doors = Room::get_doors(&mundane);

        let distances = get_connects(&mundane, &doors);
        (
            name,
            Room {
                mundane,
                recursive,
                doors,
                distances,
            },
        )
    }

    fn get_doors(grid: &Vec<Vec<bool>>) -> [(DirectionAxes, (usize, usize)); 4] {
        let mid_width = (grid.width() - 1) / 2;
        let mid_height = (grid.height() - 1) / 2;
        let doors = [
            (DirectionAxes::Up, (mid_width, 0)),
            (DirectionAxes::Right, (grid.width() - 1, mid_height)),
            (DirectionAxes::Down, (mid_width, grid.height() - 1)),
            (DirectionAxes::Left, (0, mid_height)),
        ];

        for door in doors {
            assert!(grid.getxy_pos(door.1).is_some_and(|p| !p))
        }

        doors
    }
}

pub fn solve(input: &str) -> (Option<u64>, Option<u64>) {
    let mut rooms: HashMap<char, Room> = HashMap::new();

    input
        .replace("\r", "")
        .split("\n\n\n")
        .map(|block| Room::from_block(block))
        .for_each(|(name, room)| {
            rooms.insert(name, room);
        });

    (None, None)
}

fn get_connects(
    room: &Vec<Vec<bool>>,
    doors: &[(DirectionAxes, (usize, usize)); 4],
) -> Vec<(DirectionAxes, DirectionAxes, usize)> {
    DirectionAxes::iterator()
        .combinations(2)
        .filter_map(|sides| {
            let from = sides[0];
            let to = sides[1];
            bfs(
                &room,
                doors.iter().find(|(side, _)| side == from).unwrap().1,
                doors.iter().find(|(side, _)| side == to).unwrap().1,
            )
            .map(|dist| (*from, *to, dist))
        })
        .collect_vec()
}

fn bfs(room: &Vec<Vec<bool>>, from: (usize, usize), to: (usize, usize)) -> Option<usize> {
    let mut queue = VecDeque::new();
    queue.push_back((from, 0));

    let mut seen = vec![vec![false; room.width()]; room.height()];
    *seen.getxy_pos_mut(from).unwrap() = true;

    while let Some((current, dist)) = queue.pop_front() {
        if current == to {
            return Some(dist);
        }

        for dir in DirectionAxes::iterator() {
            if let Some(next) = dir.checked_step_usize(current) {
                if room.getxy_pos(next) == Some(&true) {
                    continue;
                }
                if seen.getxy_pos(next) == Some(&false) {
                    queue.push_back((next, dist + 1));
                    seen[next.1][next.0] = true;
                }
            }
        }
    }

    None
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
