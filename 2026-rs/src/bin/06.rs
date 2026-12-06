use std::collections::{HashMap, HashSet};

use advent_of_code::Grid;
use itertools::Itertools;

advent_of_code::solution!(6);

pub fn solve(input: &str) -> (Option<u64>, Option<u64>) {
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
    let mut grid = vec![vec![0u32; 10]; 10];

    let corners = connections.iter().filter(|c| c.1.len() == 2).collect_vec();
    grid[0][0] = *corners[0].0;
    connected.insert(grid[0][0]);
    let mut max_width = None;

    // Build the top row first
    for x in 0..grid.width() {
        if let Some(top_edge) = candidates
                    .iter()
                    .filter(|c| {
                        connections[c]
                            .iter()
                            .filter(|n| !connected.contains(n))
                            .count()
                            <= 2
                    })
                    .next() {

                    }
    }

    for y in 0..grid.height() {
        for x in 0..grid.width() {
            if max_width.is_some_and(|m| x > m) {
                // exceeded known max width
                break;
            }
            let pos = (x, y);
            let v = grid[y][x];
            if v != 0 {
                continue;
            }
            // Get the numbers that are already present nearby
            let neighbours = grid
                .neighbours_axis(pos)
                .filter(|n| *n.1 != 0)
                .collect_vec();
            let candidates = neighbours
                .iter()
                // Get their possible connections
                .flat_map(|neighbour| &connections[neighbour.1])
                // Remove those which are already connected
                .filter(|candidate| !connected.contains(*candidate))
                .collect_vec();

            // If top row, only consider candidates who themselves have at most 2 unconnected neighbours
            if y == 0 {
                if let Some(top_edge) = candidates
                    .iter()
                    .filter(|c| {
                        connections[c]
                            .iter()
                            .filter(|n| !connected.contains(n))
                            .count()
                            <= 2
                    })
                    .next()
                {
                    grid[pos.1][pos.0] = **top_edge;
                    connected.insert(**top_edge);
                } else {
                    // We're done with this top row
                    max_width = Some(x + 1);
                    continue;
                }
            }

            // Those are the candidate for the current position
            // If there are two candidates for the number, we're on an edge (?)
        }
        break;
    }

    grid.show_display();

    (None, None)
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
