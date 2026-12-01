use std::{collections::HashMap, hash::Hash};

use itertools::Itertools;

advent_of_code::solution!(1);

pub fn solve(input: &str) -> (Option<u64>, Option<u64>) {
    // let mut ids = vec![0usize; 1024];
    // let mut counts = vec![0usize; 6];
    let mut counts: HashMap<&str, u64> = HashMap::new();

    for line in input.lines() {
        if let Some(count) = counts.get_mut(line) {
            *count += 1;
        } else {
            counts.insert(line, 1);
        }
    }

    let top_3: u64 = counts
        .iter()
        .sorted_by(|a, b| b.1.cmp(a.1))
        .take(3)
        .map(|(k, _)| k.parse::<u64>().unwrap())
        .product();

    (Some(top_3), None)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solve() {
        let result = solve(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, (Some(186276), None));
    }
}
