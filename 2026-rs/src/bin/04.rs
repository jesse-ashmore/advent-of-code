use std::{option, str::FromStr};

use itertools::{Itertools, Permutations};

advent_of_code::solution!(4);

#[derive(Clone, Copy, Debug)]
struct Color(Option<u8>);

impl From<char> for Color {
    fn from(value: char) -> Self {
        match value {
            'r' => Color(Some(0)),
            'o' => Color(Some(1)),
            'y' => Color(Some(2)),
            'g' => Color(Some(3)),
            'b' => Color(Some(4)),
            'v' => Color(Some(5)),
            '?' => Color(None),
            _ => panic!("Unexpected char"),
        }
    }
}

pub fn solve(input: &str) -> (Option<u64>, Option<u64>) {
    let barcodes = input
        .lines()
        .filter(|l| !l.is_empty())
        .map(|line| line.chars().map(Color::from).collect_vec())
        .collect_vec();

    (
        Some(
            barcodes
                .iter()
                .map(|b| find_shortest_instruction(b).len() as u64)
                .sum(),
        ),
        None,
    )
}

fn find_shortest_instruction(barcode: &[Color]) -> Vec<Color> {
    // Start with the smallest possible instruction.
    for length in 1..barcode.len() {
        let slice = &barcode[0..length];
        let missing_colors = barcode.iter().filter(|c| c.0.is_none()).count();
        // Try every possible combination of colors for the missing ones.
        'trial: for mut replacements in get_possible_repairs(missing_colors) {
            // println!(
            //     "{:?} {:?} {} {:?}",
            //     barcode, slice, missing_colors, replacements
            // );
            let trial = slice
                .iter()
                .map(|c| c.0.unwrap_or_else(|| replacements.pop().unwrap()))
                .collect_vec();

            for check_slice in barcode[length..].chunks(length) {
                // FIXME: This zip may not be correct
                // FIXME: ??? is not working
                for (a, rep) in check_slice.iter().zip(&trial) {
                    if let Some(v) = a.0 {
                        if v != *rep {
                            continue 'trial;
                        }
                    } else {
                        // Doesn't matter what the slice is if we can pick anything here
                        // TODO(optimization): Could potentially avoid picking a value for some "?" entirely
                        //  if we know they'll intersect with other "?" later in the slice
                        continue;
                    }
                }
            }
            return dbg!(trial.iter().map(|v| Color(Some(*v))).collect_vec());
        }
    }

    vec![]
}

fn get_possible_repairs(count: usize) -> Permutations<std::ops::RangeInclusive<u8>> {
    return (0..=5).permutations(count);
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solve() {
        let result = solve(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, (Some(16), None));
    }
}
