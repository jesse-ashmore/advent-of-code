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

    for ((x, y), _) in forest.scan().filter(|(_, tree)| **tree) {
        let top_left = (x as i32, y as i32);
        for extent in
            1..(forest.width() as i32 - top_left.0).max(forest.height() as i32 - top_left.1)
        {
            for rot in 0..extent {
                // Apply the rotation as offsets from the previous corner.
                // Initial attempt tried to rotate from the starting corner rather than
                // the 'center' of each square.
                let top_right = top_left.add(&(extent - rot, rot));
                let bottom_right = top_right.add(&(-rot, extent - rot));
                let bottom_left = bottom_right.add(&(-(extent - rot), -rot));
                let corners = [top_left, top_right, bottom_right, bottom_left];

                if any(corners, |corner| {
                    let tree = forest.getxy_pos((corner.0 as usize, corner.1 as usize));
                    return tree.is_none() || !tree.unwrap();
                }) {
                    // Missing tree at corner or out of bounds, move on to next rotation.
                    continue;
                }
                // All corners have a tree.
                squares.push((top_left, extent, rot));
            }
        }
    }

    (
        Some(squares.iter().filter(|(_, _, rot)| *rot == 0).count() as u64),
        Some(squares.len() as u64),
    )
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solve() {
        let result = solve(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, (Some(5), Some(6)));
    }
}
