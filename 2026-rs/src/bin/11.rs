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

    fn reverse_range(&self, range: (i64, i64)) -> (i64, i64) {
        match self {
            Operation::AddNum(n) => (range.0 - n, range.1 - n),
            Operation::SubNum(n) => (range.0 + n, range.1 + n),
            // I don't really get this.
            Operation::NumSub(n) => (n - range.1, n - range.0),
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

    let solved_ranges = solve_program(&instructions, 2026);
    (
        Some(run_program(&instructions, 2026)),
        Some(
            solved_ranges
                .iter()
                .map(|(start, end)| end - start + 1)
                .sum::<i64>(),
        ),
    )
}

// Modified from https://github.com/wilkotom/AdventOfCode/blob/main/rust/2026/day11/src/main.rs
// I found the expression of range splitting confusing when optimized in a single arm for
// each predicate, so I split them out to help me visualize where each range comes from
// and how its modified before being included in other ranges.
fn solve_program(instructions: &[Instruction], input: i64) -> Vec<(i64, i64)> {
    let mut ranges = vec![(input, input)];

    for inst in instructions.iter().rev() {
        let mut new_ranges = Vec::new();
        for output in &ranges {
            // What the operation would take to produce the current range, working backwards.
            let input = inst.operation.reverse_range(*output);

            match &inst.predicate {
                Some(pred) => {
                    // Apply the predicate as a clamp to the target range.
                    let skipped_range = match pred {
                        Pred::Gt(v) => (output.0, output.1.min(*v)),
                        Pred::Lt(v) => (output.0.max(*v), output.1),
                    };

                    // Then to the reverse of the target range (input)
                    let applied_range = match pred {
                        Pred::Gt(v) => (input.0.max(v + 1), input.1),
                        Pred::Lt(v) => (input.0, input.1.min(v - 1)),
                    };

                    // Since we're dealing with ranges, it's possible that a slice of the target output range
                    // survives without being transformed.
                    if skipped_range.0 <= skipped_range.1 {
                        new_ranges.push(skipped_range);
                    }

                    // For the slice that is transformed, only preserve the slice of input that satisfied the predicate.
                    if applied_range.0 <= applied_range.1 {
                        new_ranges.push(applied_range);
                    }
                }
                // No predicate, always applied.
                None => new_ranges.push(input),
            };
        }
        ranges = merge_intervals(new_ranges);
    }
    ranges
}

fn merge_intervals(mut intervals: Vec<(i64, i64)>) -> Vec<(i64, i64)> {
    if intervals.is_empty() {
        return Vec::new();
    }
    let mut new_intervals = Vec::new();
    intervals.sort();
    let mut current_interval = intervals[0];
    for next in &intervals[1..] {
        // Extend the current range if another starts before the initial ends.
        if next.0 <= current_interval.1 + 1 {
            current_interval = (current_interval.0, current_interval.1.max(next.1));
        } else {
            new_intervals.push(current_interval);
            current_interval = *next;
        }
    }
    new_intervals.push(current_interval);

    new_intervals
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
        assert_eq!(result, (Some(3545), Some(40)));
    }
}
