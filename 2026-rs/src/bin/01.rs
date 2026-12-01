use std::collections::HashMap;

use itertools::Itertools;

advent_of_code::solution!(1);

pub fn solve(input: &str) -> (Option<u64>, Option<u64>) {
    // let mut ids = vec![0usize; 1024];
    // let mut counts = vec![0usize; 6];
    let mut counts: HashMap<&str, u64> = HashMap::new();

    for line in input.lines() {
        if line.is_empty() {
            continue;
        }
        if let Some(count) = counts.get_mut(line) {
            *count += 1;
        } else {
            counts.insert(line, 1);
        }
    }

    let mut sorted = counts.iter().sorted_by(|a, b| a.1.cmp(b.1));

    let bottom_3 = sorted
        .by_ref()
        .take(3)
        .map(|(k, _)| k.parse::<u64>().unwrap())
        .product();
    let top_3 = sorted
        .skip(counts.len() - 3 - 3)
        .take(3)
        .map(|(k, _)| k.parse::<u64>().unwrap())
        .product();

    (Some(top_3), Some(bottom_3))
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
