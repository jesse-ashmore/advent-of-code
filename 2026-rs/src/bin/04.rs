use itertools::{repeat_n, Itertools, MultiProduct};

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
impl ToString for Color {
    fn to_string(&self) -> String {
        match self {
            Color(Some(0)) => String::from("r"),
            Color(Some(1)) => String::from("o"),
            Color(Some(2)) => String::from("y"),
            Color(Some(3)) => String::from("g"),
            Color(Some(4)) => String::from("b"),
            Color(Some(5)) => String::from("v"),
            Color(None) => String::from('?'),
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
                .enumerate()
                .map(|(i, b)| {
                    let shortest = find_shortest_instruction(b);
                    // println!(
                    //     "{}: {}",
                    //     b.iter().map(Color::to_string).collect::<String>(),
                    //     shortest.iter().map(Color::to_string).collect::<String>()
                    // );
                    return shortest.len() as u64;
                })
                .sum(),
        ),
        None,
    )
}

fn to_string(s: &[Color]) -> String {
    s.iter().map(Color::to_string).collect::<String>()
}

fn find_shortest_instruction(barcode: &[Color]) -> Vec<Color> {
    // Start with the smallest possible instruction.
    for length in 1..=barcode.len() {
        let slice = &barcode[0..length];
        let missing_colors = slice.iter().filter(|c| c.0.is_none()).count();
        // Try every possible combination of colors for the missing ones.
        // TODO(optimization): Could potentially avoid picking a value for some "?" entirely
        //  if we know they'll intersect with other "?" later in the slice
        // println!("{:?} {:?} {}", barcode, slice, missing_colors);

        if missing_colors > 0 {
            let repairs = get_possible_repairs(missing_colors).collect_vec();

            for mut replacements in repairs {
                let trial = slice
                    .iter()
                    .map(|c| c.0.unwrap_or_else(|| replacements.pop().unwrap()))
                    .collect_vec();

                if to_string(barcode) == "???gr???" {
                    println!("Trial: {:?} Replacements: {:?}", trial, replacements);
                }

                if can_print(barcode, &trial) {
                    return trial.iter().map(|v| Color(Some(*v))).collect_vec();
                }
            }
        } else {
            if can_print(barcode, &slice.iter().map(|c| c.0.unwrap()).collect_vec()) {
                return slice.to_vec();
            }
        }
    }

    unreachable!("Found no solution");
}

fn can_print(barcode: &[Color], trial: &Vec<u8>) -> bool {
    for (i, check) in barcode.iter().enumerate() {
        // Only need to check the readable colors.
        if let Some(v) = check.0 {
            if v != trial[i % trial.len()] {
                return false;
            }
        }
    }
    true
}

fn get_possible_repairs(count: usize) -> MultiProduct<std::ops::RangeInclusive<u8>> {
    return repeat_n(0..=5, count).multi_cartesian_product();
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
