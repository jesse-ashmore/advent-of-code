use std::{
    collections::{BinaryHeap, HashMap},
    fs,
};

const EXAMPLE_INPUT: &str = "input/example";
const REAL_INPUT: &str = "input/real";

fn main() {
    let input = fs::read_to_string(REAL_INPUT).unwrap();

    let connectors = parse_input(&input);

    let max_strength_by_length = find_max_strength(&connectors);
    println!(
        "The strength of the strongest bridge is: {}",
        max_strength_by_length.values().max().unwrap()
    );

    let longest = max_strength_by_length.keys().max().unwrap();
    println!(
        "The strongest, longest bridge is: {}",
        max_strength_by_length.get(longest).unwrap()
    );
}

fn find_max_strength(connectors: &[Connector]) -> HashMap<usize, u32> {
    let mut strength_by_length: HashMap<usize, u32> = HashMap::new();
    let mut heap: BinaryHeap<State> = BinaryHeap::new();
    for initial_connector in connectors.iter().filter(|c| c.is_initial()) {
        let as_connected = Connector {
            pins: initial_connector.pins,
            free: Some(if initial_connector.pins.0 != 0 {
                initial_connector.pins.0
            } else {
                initial_connector.pins.1
            }),
        };
        heap.push(State {
            bridge: vec![as_connected],
            strength: initial_connector.connector_strength(),
        });
    }

    // TODO(Optimization): bail if possible strength from remaining connectors and< current best
    while let Some(state) = heap.pop() {
        if let Some(best) = strength_by_length.get_mut(&state.bridge.len()) {
            if state.strength > *best {
                *best = state.strength
            }
        } else {
            strength_by_length.insert(state.bridge.len(), state.strength);
        }

        let options = connectors
            .iter()
            .filter_map(|c| state.bridge.last().unwrap().try_connect(c));

        for next_connector in options {
            // Don't try to re-use a connector.
            if state
                .bridge
                .iter()
                .map(|b| b.pins)
                .any(|p| p == next_connector.pins)
            {
                continue;
            }
            let mut new_bridge = state.bridge.clone();
            new_bridge.push(next_connector);
            heap.push(State {
                bridge: new_bridge,
                strength: state.strength + next_connector.connector_strength(),
            });
        }
    }

    strength_by_length
}

#[derive(Eq, PartialEq)]
struct State {
    // TODO(Optimization): u64 bitmask to represent chosen + available connectors
    bridge: Vec<Connector>,
    strength: u32,
}

impl<'a> PartialOrd for State {
    fn partial_cmp(&self, other: &Self) -> Option<std::cmp::Ordering> {
        self.strength.partial_cmp(&other.strength)
    }
}
impl<'a> Ord for State {
    fn cmp(&self, other: &Self) -> std::cmp::Ordering {
        self.strength.cmp(&other.strength)
    }
}

fn parse_input(input: &str) -> Vec<Connector> {
    input.lines().map(Connector::from_line).collect()
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
struct Connector {
    pins: (u8, u8),
    // The remaining free pin on an already connected pin.
    free: Option<u8>,
}

impl Connector {
    fn is_initial(self) -> bool {
        self.pins.0 == 0 || self.pins.1 == 0
    }

    fn try_connect(&self, other: &Self) -> Option<Connector> {
        if self.free.is_none() {
            unreachable!("Tried to join a disconnected connector")
        }
        if let Some(free) = self.free {
            if other.pins.0 == free {
                return Some(Connector {
                    pins: other.pins,
                    free: Some(other.pins.1),
                });
            } else if other.pins.1 == free {
                return Some(Connector {
                    pins: other.pins,
                    free: Some(other.pins.0),
                });
            }
        }
        None
    }

    fn connector_strength(&self) -> u32 {
        self.pins.0 as u32 + self.pins.1 as u32
    }

    fn from_line(line: &str) -> Connector {
        let (a, b) = line.split_once('/').unwrap();
        return match (a.parse(), b.parse()) {
            (Ok(a), Ok(b)) => Connector {
                pins: (a, b),
                free: None,
            },
            _ => panic!("Invalid connector format"),
        };
    }
}
