advent_of_code::solution!(1);

pub fn solve(_input: &str) -> (Option<u64>, Option<u64>) {
    println!("Hello world!");
    (Some(1), Some(2))
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solve() {
        let result = solve("");
        assert_eq!(result, (Some(1), Some(2)));
    }
}
