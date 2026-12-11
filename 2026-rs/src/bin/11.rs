use itertools::Itertools;

advent_of_code::solution!(11);

enum Pred {
    Lt(i64),
    Gt(i64),
}

enum Operation {
    AddNum(i64),
    SubNum(i64),
    NumSub(i64),
}

impl Operation {
    fn apply(&self, acc: i64) -> i64 {
        match self {
            Operation::AddNum(n) => acc + n,
            Operation::SubNum(n) => acc - n,
            Operation::NumSub(n) => n - acc,
        }
    }
}

struct Instruction {
    operation: Operation,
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

        let operation = match lhs.split(" ").collect_vec()[..] {
            ["acc", "+", num] => Operation::AddNum(num.parse::<i64>().unwrap()),
            ["acc", "-", num] => Operation::SubNum(num.parse::<i64>().unwrap()),
            [num, "-", "acc"] => Operation::NumSub(num.parse::<i64>().unwrap()),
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

    (Some(run_program(&instructions, 2026)), None)
}

fn run_program(instructions: &[Instruction], input: i64) -> i64 {
    let mut acc = input;
    for inst in instructions {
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

        acc = inst.operation.apply(acc);
    }

    acc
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
