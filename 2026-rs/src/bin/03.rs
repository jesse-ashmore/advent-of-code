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
            let top_right = top_left.add(&(extent, 0));
            let bottom_right = top_left.add(&(extent, extent));
            let bottom_left = top_left.add(&(0, extent));

            'rotation_check: for rot in 0..extent {
                // If our rotation will exceed forest bounds, skip.
                if top_left.0 + (extent - rot) > forest.width() - 1
                    || top_left.1 + extent - rot > forest.height() - 1
                    || top_left.0 as i32 - ((extent - rot) as i32) < 0
                {
                    continue;
                }
                let shift = rot as i32;
                let rotated_top_right = top_right.add(&(-shift as usize, shift as usize));
                let rotated_bottom_right = bottom_right.add(&(-shift as usize, 0));
                let rotated_bottom_left = bottom_left.add(&(-shift as usize, -shift as usize));

                for corner in [
                    top_left,
                    rotated_top_right,
                    rotated_bottom_right,
                    rotated_bottom_left,
                ] {
                    if let Some(tree_found) = forest.getxy_pos(corner) {
                        // Missing tree at corner, move on to next rotation;
                        if !tree_found {
                            continue 'rotation_check;
                        }
                    } else {
                        // Exceeded bounds. Might be able to remove this
                        break 'corner_check;
                    }
                }
                // All corners have a tree.
                squares.push((top_left, extent, rot));
            }
        }
    }

    (Some(squares.iter().filter(|(_,_, rot)| *rot == 0).count() as u64), None)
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
