use std::collections::{HashMap, HashSet};

use advent_of_code::{Grid, Pos2D};
use itertools::{any, Itertools};

advent_of_code::solution!(3);

pub fn solve(input: &str) -> (Option<u64>, Option<u64>) {
    let forest = input
        .lines()
        .filter(|l| !l.is_empty())
        .map(|l| l.chars().map(|c| c == '#').collect_vec())
        .collect_vec();

    let mut squares = Vec::new();

    for (top_left, _) in forest.scan().filter(|(_, tree)| **tree) {
        'corner_check: for extent in 1..(forest.width() - top_left.0) {
            let corners = [
                forest.getxy_pos(top_left.add(&(extent, 0))), // Top right
                forest.getxy_pos(top_left.add(&(extent, extent))), // Bottom right
                forest.getxy_pos(top_left.add(&(0, extent))), // Bottom left
            ];

            for corner in corners {
                if let Some(tree_found) = corner {
                    // Missing tree at corner, move on to next extent position;
                    if !tree_found {
                        continue 'corner_check;
                    }
                } else {
                    // Exceeded bounds.
                    break 'corner_check;
                }
            }

            // All corners have a tree.
            squares.push((top_left, extent));
        }
    }

    (Some(squares.len() as u64), None)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solve() {
        let result = solve(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, (Some(5), None));
    }
}
