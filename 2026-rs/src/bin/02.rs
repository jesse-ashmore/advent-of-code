use std::collections::HashMap;

use itertools::Itertools;

advent_of_code::solution!(2);

#[derive(Debug, Clone, Copy, PartialEq, Eq, Hash)]
struct Color(char, u8);

impl Color {
    fn dist_to_next(&self, current: u64) -> u8 {
        let current_color = current.rem_euclid(6) as u8;
        let target_color = self.1;

        let diff = target_color.abs_diff(current_color);
        if current_color < target_color {
            return diff;
        }

        return 6 - diff;
    }

    fn from_char(c: char) -> Self {
        match c {
            'r' => Color('r', 0),
            'o' => Color('o', 1),
            'y' => Color('y', 2),
            'g' => Color('g', 3),
            'b' => Color('b', 4),
            'v' => Color('v', 5),
            _ => panic!("Unexpected char"),
        }
    }
}

pub fn solve(input: &str) -> (Option<u64>, Option<u64>) {
    let program = input
        .lines()
        .next()
        .unwrap()
        .chars()
        .map(Color::from_char)
        .collect_vec();

    let mut instruction_count = [0u64; 6];

    let mut position = 0;
    for waypoint in program.iter() {
        position += waypoint.dist_to_next(position) as u64;
        instruction_count[waypoint.1 as usize] += 1;
    }

    let mut farthest_position: u64 = 0;
    // Starting from r, then v as the furthest, ....
    for target_color in [
        Color('r', 0), // Starting from r...
        Color('v', 5), // ...then v is furthest, and so on.
        Color('b', 3),
        Color('g', 4),
        Color('y', 2),
        Color('o', 1),
    ] {
        let count = instruction_count[target_color.1 as usize];
        if count == 0 {
            continue;
        }
        farthest_position += target_color.dist_to_next(farthest_position) as u64;
        farthest_position += 6 * (count - 1);
    }

    (Some(position), Some(farthest_position))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solve() {
        let result = solve(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, (Some(16), None));
    }

    #[test]
    fn test_color_next() {
        // roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv
        //  ^ robot travels distance 1 to next orange waypoint
        assert_eq!(Color::from_char('o').dist_to_next(0), 1);

        // roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv
        //     ^ robot travels distance 3 to next blue waypoint
        assert_eq!(Color::from_char('b').dist_to_next(1), 3);

        // roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv
        //           ^ robot travels distance 6 to next blue waypoint
        assert_eq!(Color::from_char('b').dist_to_next(4), 6);

        // roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv
        //            ^ robot travels distance 1 to next violet waypoint
        assert_eq!(Color::from_char('v').dist_to_next(10), 1);

        // roygbvroygbvroygbvroygbvroygbvroygbvroygbvroygbv
        //                 ^ robot travels distance 5 to next blue waypoint
        assert_eq!(Color::from_char('b').dist_to_next(11), 5);
    }
}
