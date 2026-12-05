use itertools::Itertools;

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

    let super_barcode = barcodes.concat();

    (
        Some(
            barcodes
                .iter()
                .map(|barcode| find_shortest_instruction(barcode) as u64)
                .sum(),
        ),
        Some(find_shortest_instruction(&super_barcode) as u64),
    )
}

fn find_shortest_instruction(barcode: &[Color]) -> usize {
    'slice: for length in 1..=barcode.len() {
        for i in 0..length {
            if !has_single_solution(barcode, length, i) {
                continue 'slice;
            }
        }
        return length;
    }

    unreachable!("Found no solution");
}

/// Validates that, at most, a single color is required at every pos with step size
/// len throughout the barcode.
fn has_single_solution(barcode: &[Color], length: usize, pos: usize) -> bool {
    return (0..barcode.len())
        .skip(pos)
        .step_by(length)
        .filter(|i| *i < barcode.len())
        .filter_map(|i| barcode[i].0)
        .unique()
        .nth(1)
        .is_none();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solve() {
        let result = solve(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, (Some(31), Some(16)));
    }
}
