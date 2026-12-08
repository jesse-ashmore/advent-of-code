advent_of_code::solution!(8);

fn parse_input(mut lines: std::str::Lines<'_>) -> (&str, usize, usize) {
    let seed = lines
        .next()
        .and_then(|l| l.trim().strip_prefix("Seed: "))
        .unwrap();
    let pass_start: usize = lines
        .next()
        .and_then(|l| l.trim().strip_prefix("Password start: "))
        .unwrap()
        .parse()
        .unwrap();
    let pass_length: usize = lines
        .next()
        .and_then(|l| l.trim().strip_prefix("Password length: "))
        .unwrap()
        .parse()
        .unwrap();
    (seed, pass_start, pass_length)
}

pub fn solve(input: &str) -> (Option<String>, Option<String>) {
    let (seed, pass_start, pass_length) = parse_input(input.lines());

    let mut password = Vec::new();
    for i in 0..pass_length {
        password.push(get_char_in_password(pass_start - 1 + i, seed));
    }

    let mut password_long = Vec::new();
    for i in 0..pass_length {
        password_long.push(get_char_in_password(
            pass_start + 100000000000000 - 1 + i,
            seed,
        ));
    }

    (
        Some(password.iter().collect()),
        Some(password_long.iter().collect()),
    )
}

fn get_char_in_password(at: usize, seed: &str) -> char {
    // TODO(optimize): Memoize the slices
    // TODO(optimize): We can actually just predict the next slice once we know the starting one
    let mut slices = Vec::new();
    let mut n = 0;
    while (n * (n + 1) / 2) + seed.len() <= at {
        let from = ((n * (n + 1)) / 2) + seed.len();
        slices.push((n + 1, from, from + n + 1));
        n += 1;
    }

    let mut reduce = at;
    while reduce >= seed.len() {
        let &(size, from, to) = slices
            .iter()
            .find(|(_, from, to)| reduce >= *from && reduce < *to)
            .unwrap();

        let within_slice = reduce - from;
        let flipped = size - 1 - within_slice;
        let new_index = (size - 1) + flipped;
        // println!(
        //     "Looking at slice {}: {}..{} - previous index: {} - new slice index: {} -> {} after flip - new index: {}",
        //     size, from, to, reduce, within_slice, flipped, new_index
        // );
        reduce = new_index;
    }

    seed.chars().nth(reduce).unwrap()
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solve() {
        let result = solve(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, (Some("dceacbed".to_string()), None));
    }
}
