use std::{
    collections::{BinaryHeap, HashSet, VecDeque},
    iter::zip,
    vec,
};

use advent_of_code::{Direction, DirectionAxes, Grid, Pos2D};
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

    let individuals = lakebeds
        .iter()
        .map(|lakebed| {
            lakebed
                .iter()
                .map(|lab| robot_safety_procedure(lab) as u64)
                .sum::<u64>()
        })
        .product();
    let group = lakebeds
        .iter()
        .map(|lakebed| robot_group_safety_procedure(lakebed))
        .product();

    (Some(individuals), Some(group))
}

#[derive(Debug)]
struct State(Vec<(usize, usize)>, usize, usize);

impl Ord for State {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.1.partial_cmp(&other.1).unwrap().reverse()
    }
}

impl Eq for State {}

impl PartialEq for State {
    fn eq(&self, other: &Self) -> bool {
        self.1 == other.1
    }
}

impl PartialOrd for State {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        Some(self.1.partial_cmp(&other.1).unwrap().reverse())
    }
}

fn robot_group_safety_procedure(labs: &[Labyrinth]) -> u64 {
    let mut heap: BinaryHeap<State> = BinaryHeap::new();
    heap.push(State(
        labs.iter().map(|lab: &Labyrinth| lab.robot).collect_vec(),
        0 + labs
            .iter()
            .map(|lab: &Labyrinth| lab.grid.getxy_pos(lab.robot).unwrap().1)
            .max()
            .unwrap(),
        0usize,
    ));

    let mut seen: HashSet<_> = HashSet::new();

    let end = labs.iter().map(|lab: &Labyrinth| lab.shelter).collect_vec();
    while let Some(State(positions, _, cost)) = heap.pop() {
        if positions == end {
            return cost as u64;
        }
        if !seen.insert(positions.clone()) {
            continue; // already expanded at an equal or lower cost
        }

        for dir in DirectionAxes::iterator() {
            let mut new_positions: Vec<(usize, usize)> = Vec::with_capacity(positions.len());
            // Heuristic (max remaining distance), built in the same pass.
            let mut h = 0;
            for (lab, &current) in labs.iter().zip(&positions) {
                let moved = dir.step_usize(current);
                let pos = if lab
                    .grid
                    .getxy_pos(moved)
                    .expect("Tried to move out of grid (through wall).")
                    .0
                {
                    moved
                } else {
                    current
                };
                h = h.max(lab.grid.getxy_pos(pos).unwrap().1);
                new_positions.push(pos);
            }

            if new_positions == positions || seen.contains(&new_positions) {
                continue;
            }

            let new_cost = cost + 1;
            heap.push(State(new_positions, new_cost + h, new_cost));
        }
    }

    unreachable!("No solution found");
}

fn robot_safety_procedure(lab: &Labyrinth) -> usize {
    let mut steps = Vec::new();
    let mut current = (lab.robot, lab.grid.getxy_pos(lab.robot).unwrap().1);
    while current.0 != lab.shelter {
        let (dir, next_pos, (_, next_dist)) = lab
            .grid
            .neighbours_axis(current.0)
            .filter(|(_, _, (_, next_dist))| *next_dist < current.1)
            .next()
            .unwrap();
        current = (next_pos, *next_dist);
        steps.push(dir);
    }

    steps.len()
}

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
        labyrinths.push(create_labyrinth(&lakebed, robot, shelter));
    }

    labyrinths
}

fn create_labyrinth(
    grid: &Vec<Vec<bool>>,
    robot: (usize, usize),
    shelter: (usize, usize),
) -> Labyrinth {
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

    let mut queue: VecDeque<((usize, usize), usize)> = VecDeque::new();
    queue.push_back((shelter.sub(shift), 0));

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

    Labyrinth {
        robot: robot.sub(shift),
        shelter: shelter.sub(shift),
        grid: with_distances,
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solve() {
        let result = solve(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, (Some(48384), Some(21 * 16 * 34)));
    }
}
