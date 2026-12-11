use itertools::Itertools;

advent_of_code::solution!(11);

enum Pred {
    Lt(i64),
    Gt(i64),
}

struct Instruction {
    operation: Box<dyn Fn(i64) -> i64>,
    predicate: Option<Pred>,
}

impl Instruction {
    fn from_str(s: &str) -> Self {
        let parts = s
            .strip_prefix("acc = ")
            .unwrap()
            .split(" if ")
            .collect_vec();

        let lhs = parts[0];

        let operation: Box<dyn Fn(i64) -> i64> = match lhs.split(" ").collect_vec()[..] {
            ["acc", "+", num] => num
                .parse::<i64>()
                .map(|n| Box::new(move |acc| acc + n))
                .unwrap(),
            ["acc", "-", num] => num
                .parse::<i64>()
                .map(|n| Box::new(move |acc| acc - n))
                .unwrap(),
            [num, "+", "acc"] => num
                .parse::<i64>()
                .map(|n| Box::new(move |acc| n + acc))
                .unwrap(),
            [num, "-", "acc"] => num
                .parse::<i64>()
                .map(|n| Box::new(move |acc| n - acc))
                .unwrap(),
            _ => panic!("Unrecognized pattern."),
        };

        let predicate = match parts
            .iter()
            .nth(1)
            .and_then(|v| Some(v.split(" ").collect_vec()))
        {
            Some(parts) => match parts[..] {
                ["acc", "<", num] => Some(Pred::Lt(num.parse::<i64>().unwrap())),
                ["acc", ">", num] => Some(Pred::Gt(num.parse::<i64>().unwrap())),
                _ => panic!("Unrecognized pattern."),
            },
            None => None,
        };

        Instruction {
            operation,
            predicate,
        }
    }
}

pub fn solve(input: &str) -> (Option<i64>, Option<i64>) {
    let instructions = input
        .lines()
        .filter(|line| !line.is_empty())
        .map(Instruction::from_str)
        .collect_vec();

    let mut acc = 2026;
    for inst in &instructions {
        match inst.predicate {
            Some(Pred::Lt(v)) => {
                if !(acc < v) {
                    continue;
                }
            }
            Some(Pred::Gt(v)) => {
                if !(acc > v) {
                    continue;
                }
            }
            _ => (),
        }

        acc = (inst.operation)(acc);
    }
    (Some(acc), None)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_solve() {
        let result = solve(&advent_of_code::template::read_file("examples", DAY));
        assert_eq!(result, (Some(3545), None));
    }
}
