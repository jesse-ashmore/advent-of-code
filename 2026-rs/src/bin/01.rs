use std::collections::HashMap;

use itertools::Itertools;

advent_of_code::solution!(1);

pub fn solve(input: &str) -> (Option<u64>, Option<u64>) {
    let mut ids = vec![0usize; 1024];
    for line in input.lines() {
        if line.is_empty() {
            continue;
        }
        let id = line.parse::<usize>().unwrap();
        ids[id] += 1;
    }

    let sorted = ids
        .iter()
        .enumerate()
        .filter(|(k, v)| **v > 0)
        .sorted_by(|a, b| a.1.cmp(b.1))
        .map(|(k, _)| k as u64)
        .collect_vec();

    let bottom_3 = sorted.iter().take(3).product();
    let top_3 = sorted.iter().skip(sorted.len() - 3).product();

    (Some(top_3), Some(bottom_3))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solve() {
        let result = solve(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, (Some(186276), Some(193050)));
    }
}
