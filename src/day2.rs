use std::collections::HashSet;

#[derive(Clone, Copy, Debug, Eq, Hash, PartialEq)]
enum Waypoint {
    Red,
    Orange,
    Yellow,
    Green,
    Blue,
    Violet,
}

// Cheeky hack with the last value of the enum as a usize is its length - 1
const NUM_WAYPOINT_TYPES: u32 = (Waypoint::Violet as usize) as u32 + 1;

impl Waypoint {
    fn value(&self) -> u32 {
        match self {
            Self::Red => 0,
            Self::Orange => 1,
            Self::Yellow => 2,
            Self::Green => 3,
            Self::Blue => 4,
            Self::Violet => 5
        }
    }

    fn distance_to(&self, next: &Self) -> u32 {
        let diff = i32::try_from(next.value()).unwrap() - i32::try_from(self.value()).unwrap();
        let wrapper_scalar = match diff < 1 {
            true => i32::try_from(NUM_WAYPOINT_TYPES).unwrap(),
            false => 0,
        };
        (wrapper_scalar + diff) as u32
    }

    fn largest_distance_wp(&self, available_wps: &[Self]) -> Self {
        let unique_wps: HashSet<&Self> = available_wps.iter().collect();
        let max_wp = unique_wps.iter()
            .max_by_key(|wp| self.distance_to(wp)).unwrap();
        (*max_wp).clone()
    }
}

struct InvalidWaypointError(char);

impl std::fmt::Display for InvalidWaypointError {
    fn fmt(&self, f: &mut std::fmt::Formatter<'_>) -> std::fmt::Result {
        write!(f, "{}", self.0)
    }
}

impl TryFrom<char> for Waypoint {
    type Error = InvalidWaypointError;

    fn try_from(value: char) -> Result<Self, Self::Error> {
        match value {
            'r' => Ok(Waypoint::Red),
            'o' => Ok(Waypoint::Orange),
            'y' => Ok(Waypoint::Yellow),
            'g' => Ok(Waypoint::Green),
            'b' => Ok(Waypoint::Blue),
            'v' => Ok(Waypoint::Violet),
            unknown => Err(InvalidWaypointError(unknown))
        }
    }
}

fn calculate_distance_total(program: &[Waypoint]) -> u32 {
    let mut distance = 0;
    for (idx, wp) in program.iter().enumerate() {
        if idx == program.len() - 1 {
            break;
        }
        let next_el = program.get(idx + 1).unwrap();
        let delta = wp.distance_to(next_el);
        println!("Diff between {:?} -> {:?} = {}", wp, next_el, delta);
        distance += delta;
    }
    distance
}

fn maximise_distances(program: &mut Vec<Waypoint>, mut remaining_program: Vec<Waypoint>) {
    if remaining_program.is_empty() {
        return;
    }
    let start_wp = match program.last() {
        Some(wp) => *wp,
        None => Waypoint::Red // Special case where we have just started
    };
    let max_dist_wp = start_wp.largest_distance_wp(&remaining_program);
    println!("Selecting {max_dist_wp:?} as the max wp from {start_wp:?}");
    let max_wps_count = remaining_program.iter()
        .filter(|wp| **wp == max_dist_wp)
        .count();
    // Put the new maximum waypoints count onto the finished program
    program.extend(std::iter::repeat_n(max_dist_wp, max_wps_count));
    // Pop off the old waypoints from the program
    remaining_program.retain(|wp| *wp != max_dist_wp);
    // Recurse into the next biggest WP
    maximise_distances(program, remaining_program);
}

pub fn day2(input: &str) {
    let mut program: Vec<Waypoint> = input.chars()
        .filter(|w| !w.is_whitespace())
        .map(|w| Waypoint::try_from(w))
        .filter_map(|w| w.inspect_err(|e| eprintln!("Invalid waypoint designation: {e}")).ok())
        .collect();
    // Robot always starts from red point
    program.insert(0, Waypoint::Red);

    let distance = calculate_distance_total(&program);
    println!("Got unoptimised final distance of {}", distance);

    let remaining_program = program.clone();
    let mut maximised_program = Vec::with_capacity(program.len());
    maximise_distances(&mut maximised_program, remaining_program);

    let maximised_distance = calculate_distance_total(&maximised_program);
    println!("Got optimised waypoints distance of {}", maximised_distance);
}