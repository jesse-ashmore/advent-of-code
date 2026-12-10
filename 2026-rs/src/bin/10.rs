use std::{collections::VecDeque, iter::zip, vec};

use advent_of_code::{Grid, Pos2D};
use itertools::Itertools;

advent_of_code::solution!(10);

struct Labyrinth {
    robot: (usize, usize),
    shelter: (usize, usize),
    /// Each position represents (free, distance from shelter).
    grid: Vec<Vec<(bool, usize)>>,
}

pub fn solve(input: &str) -> (Option<u64>, Option<u64>) {
    let lakebeds: Vec<Vec<Labyrinth>> = input
        .split("\n\n")
        .filter(|b| !b.is_empty())
        .map(|block| parse_lakebed(block))
        .collect_vec();
    (None, None)
}

// fn robot_safety_procedure(lab: &Labyrinth) {

// }

fn parse_lakebed(s: &str) -> Vec<Labyrinth> {
    let mut lakebed = Vec::new();

    let mut robots: Vec<_> = Vec::new();
    let mut shelters: Vec<_> = Vec::new();
    for (y, line) in s.lines().enumerate() {
        let mut row = Vec::new();
        for (x, c) in line.chars().enumerate() {
            // Is empty.
            row.push(c != '#');
            if c == '@' {
                robots.push((x, y));
            } else if c == 'S' {
                shelters.push((x, y));
            }
        }
        lakebed.push(row);
    }
    let mut labyrinths = Vec::new();

    for (robot, shelter) in zip(robots, shelters) {
        let filled_grid = create_labyrinth(&lakebed, robot, shelter);
        filled_grid.show_map(|(t, _)| format!("{}", if *t { "." } else { "#" }));
        labyrinths.push(Labyrinth {
            robot,
            shelter,
            grid: filled_grid,
        });
    }

    labyrinths
}

fn create_labyrinth(
    grid: &Vec<Vec<bool>>,
    robot: (usize, usize),
    shelter: (usize, usize),
) -> Vec<Vec<(bool, usize)>> {
    let shift = &(robot.0 - 1, 0);
    let width = (1 + shelter.0 - robot.0 + 1) + 1;
    let height = (1 + shelter.1 - robot.1 + 1) + 1;
    let mut with_distances = vec![vec![(false, usize::MAX); width]; height];

    for y in robot.1..=shelter.1 {
        for x in robot.0..=shelter.0 {
            *with_distances.getxy_pos_mut((x, y).sub(shift)).unwrap() = (grid[y][x], usize::MAX)
        }
    }
    // with_distances.show_map(|(t, _)| if *t { "." } else { "#" });
    // println!();

    let relative_shelter = shelter.sub(shift);

    let mut queue: VecDeque<((usize, usize), usize)> = VecDeque::new();
    queue.push_back((relative_shelter, 0));

    while let Some((pos, distance)) = queue.pop_front() {
        if let Some(entry) = with_distances.getxy_pos_mut(pos) {
            *entry = (entry.0, distance)
        }

        for (_, next_pos, (is_empty, dist)) in with_distances.neighbours_axis(pos) {
            if *is_empty {
                if *is_empty && *dist == usize::MAX {
                    queue.push_back((next_pos, distance + 1));
                }
            }
        }
    }

    // No unallocated positions.
    assert!(with_distances
        .scan()
        .all(|(_, (free, dist))| !free || *free && *dist != usize::MAX));

    with_distances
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
