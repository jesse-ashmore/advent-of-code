use std::collections::{HashMap, HashSet};

use advent_of_code::{Grid, Pos2D};
use itertools::Itertools;

advent_of_code::solution!(6);

pub fn solve(input: &str) -> (Option<u32>, Option<String>) {
    let mut connections: HashMap<u32, Vec<u32>> = HashMap::new();
    for line in input.lines() {
        if line.is_empty() {
            continue;
        }

        let (pairs, rest) = line.split_once("-").unwrap();
        let first: u32 = pairs.parse().unwrap();

        for r in rest.split(",") {
            let other = r.parse().unwrap();
            connections.entry(first).or_insert(vec![]).push(other);
            connections.entry(other).or_insert(vec![]).push(first);
        }
    }

    let mut connected = HashSet::new();

    let corners = connections.iter().filter(|c| c.1.len() == 2).collect_vec();

    let mut top_row = Vec::new();
    top_row.push(*corners[0].0);

    // Build the top row first
    for x in 1.. {
        let last = top_row[x - 1];
        connected.insert(last);
        let candidates = &connections[&last]
            .iter()
            // Remove those which are already connected
            .filter(|candidate| !connected.contains(*candidate))
            // And which can only exist and the border
            .filter(|possible| connections[*possible].len() < 4)
            .collect_vec();

        // If the candidates includes a corner, treat it as such: set the corner and fix the grid.
        if let Some(corner) = corners
            .iter()
            .find(|(corner, _)| candidates.contains(corner))
        {
            top_row.push(*corner.0);
            break;
        }

        top_row.push(**candidates.first().unwrap());
    }

    connected.insert(*top_row.last().unwrap());

    // Fix the grid.
    let width = top_row.len();
    let height = connections.len() / width;
    let mut grid = vec![vec![0; width]; height];
    top_row
        .iter()
        .enumerate()
        .for_each(|(i, c)| grid[0][i] = *c);

    // Fill the remaining rows.
    for y in 1..grid.height() {
        for x in 0..grid.width() {
            // Look at the connections from the light above
            let mut candidates = connections[&grid[y - 1][x]]
                .iter()
                .filter(|candidate| !connected.contains(*candidate));
            // There should only be one which is not yet connected (this one)
            let candidate = candidates.next().unwrap();
            assert!(candidates.next().is_none());

            grid[y][x] = *candidate;
            connected.insert(*candidate);
        }
    }

    // Attempt to flip and rotate the grid until we have
    // a matching orientation.
    let mut location = None;
    for i in 0..8 {
        location = valid_orientation(&grid);
        if location.is_some() {
            break;
        }
        if i == 3 {
            // Flip after the 3rd rotation
            grid = grid
                .clone()
                .iter()
                .map(|row| row.clone().iter().map(|v| *v).rev().collect_vec())
                .collect_vec();
        } else {
            // Otherwise, rotate.
            grid = grid.rot90();
        }
    }

    (
        Some(grid[grid.height() / 2][grid.width() / 2]),
        Some(format!("{},{}", location.unwrap().0, location.unwrap().1)),
    )
}

fn valid_orientation(grid: &Vec<Vec<u32>>) -> Option<(i32, i32)> {
    let small = grid.width() == 3;
    let checks: [(u32, (usize, usize)); 3] = if small {
        [(1, (11, 20)), (2, (10, 22)), (3, (12, 20))]
    } else {
        [(1, (47, 30)), (2, (29, 59)), (3, (56, 35))]
    };

    // Find the offsets (difference vectors) from each check light to where it is in our grid
    let difference_vectors = checks
        .iter()
        .map(|(id, target)| {
            let light = grid.scan().find(|(_, light)| id == *light).unwrap().0;
            let safe_a = (target.0 as i32, target.1 as i32);
            let safe_b = (light.0 as i32, light.1 as i32);
            safe_a.sub(&safe_b)
        })
        .collect_vec();

    // If our orientation is correct, there should only be one unique vector
    // to all the check lights.
    if difference_vectors.iter().unique().count() == 1 {
        let diff = difference_vectors[0];
        let light = match small {
            true => grid.scan().find(|(_, id)| **id == 7).unwrap().0,
            false => grid.scan().find(|(_, id)| **id == 2026).unwrap().0,
        };
        return Some((light.0 as i32, light.1 as i32).add(&diff));
    }
    None
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solve() {
        let result = solve(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, (Some(6), Some(String::from("12,22"))));
    }
}
