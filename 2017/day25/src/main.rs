use std::{
    collections::{BinaryHeap, HashMap, HashSet},
    fs,
    hash::Hash,
    os::macos::raw::stat,
    path::Iter,
    str::Lines,
};

const EXAMPLE_INPUT: &str = "input/example";
const REAL_INPUT: &str = "input/real";

#[derive(Debug)]
enum TapeValue {
    Zero = 0,
    One = 1,
}

trait FromChar {
    fn from_char(c: char) -> Self;
}

impl FromChar for TapeValue {
    fn from_char(c: char) -> Self {
        match c {
            '0' => TapeValue::Zero,
            '1' => TapeValue::One,
            x => panic!("Unrecognized TapeValue {}", x),
        }
    }
}

#[derive(Debug)]
enum Direction {
    Left,
    Right,
}

impl FromChar for Direction {
    fn from_char(c: char) -> Self {
        match c {
            'l' => Direction::Left,
            'r' => Direction::Right,
            x => panic!("Unrecognized Direction {}", x),
        }
    }
}

fn main() {
    let input = fs::read_to_string(REAL_INPUT).expect("No input found.");

    let mut states: Vec<State> = Vec::new();
    let parts: Vec<&str> = input.split("\n\n").collect();

    for part in parts.get(1..).unwrap() {
        states.push(State::parse(*part));
    }

    let second_line = parts[0].lines().nth(1).unwrap();
    let start = "Perform a diagnostic checksum after ".len();
    let end = second_line.len() - "steps.".len();
    let checksum_steps = second_line
        .get(start..end - 1)
        .unwrap()
        .parse::<usize>()
        .unwrap();

    let mut tape: HashSet<i32> = HashSet::new();
    let mut seen = HashMap::new();

    let mut turn = 0;
    let mut cursor: i32 = 0;
    let mut state_idx = 0;
    while turn < checksum_steps {
        let snapshot = (
            state_idx,
            cursor,
            tape.iter().map(|v| v.to_string()).collect::<String>(),
        );
        if !seen.contains_key(&snapshot) {
            seen.insert(snapshot, turn);
        } else {
            println!("Seen!")
        }
        let state = &states[state_idx as usize];
        let is_one = tape.contains(&cursor);
        let op = match is_one {
            false => state.get(TapeValue::Zero),
            true => state.get(TapeValue::One),
        };

        match (&op.writes, is_one) {
            (TapeValue::Zero, true) => {
                tape.remove(&cursor);
            }
            (TapeValue::One, false) => {
                tape.insert(cursor);
            }
            _ => (),
        };

        match op.shift {
            Direction::Left => cursor -= 1,
            Direction::Right => cursor += 1,
        }

        state_idx = op.next_state;
        turn += 1;
    }

    println!("{:?}", states);

    println!("Diagnostic checksum: {}", tape.len())
}

#[derive(Debug)]
struct State(Operation, Operation);

impl State {
    fn parse(block: &str) -> Self {
        let mut lines = block.lines();
        lines.next();

        State(
            Operation::parse(&lines.by_ref().take(4).collect::<Vec<&str>>()),
            Operation::parse(&lines.by_ref().take(4).collect::<Vec<&str>>()),
        )
    }
}

impl State {
    fn get(&self, current_value: TapeValue) -> &Operation {
        match current_value {
            TapeValue::Zero => &self.0,
            TapeValue::One => &self.1,
        }
    }
}

#[derive(Debug)]
struct Operation {
    writes: TapeValue,
    shift: Direction,
    next_state: u8,
}

impl Operation {
    fn parse(block: &[&str]) -> Self {
        let mut writes = None;
        let mut shift = None;
        let mut next_state = None;

        for line in block {
            let trimmed = line.trim();

            if let Some(slice) = trimmed.strip_prefix("- Write the value ") {
                writes = Some(TapeValue::from_char(slice.chars().next().unwrap()));
            }

            if let Some(slice) = trimmed.strip_prefix("- Move one slot to the ") {
                shift = Some(Direction::from_char(slice.chars().next().unwrap()));
            }

            if let Some(slice) = trimmed.strip_prefix("- Continue with state ") {
                next_state = Some(get_state_index(slice.chars().next().unwrap()));
            }
        }

        Operation {
            writes: writes.unwrap(),
            shift: shift.unwrap(),
            next_state: next_state.unwrap(),
        }
    }
}

fn get_state_index(c: char) -> u8 {
    c as u8 - 'A' as u8
}
