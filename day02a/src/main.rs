use std::collections::HashMap;
use std::fs::read_to_string;

fn main() {
    let waypoints: HashMap<char, i32> = "roygbv".chars().enumerate().map(|(i, waypoint)| (waypoint, 1 + i as i32)).collect();
    let pattern_length = waypoints.len() as i32;
    let program: Vec<char> = read_to_string("input.txt").expect("could not read input file").trim().chars().collect();

    let mut total_distance = 0;
    // By instruction, we start at red.
    let mut position = 1;
    for step in program {
        let next_position = waypoints.get(&step).expect("could not find next waypoint").to_owned();

        if next_position <= position {
            total_distance += pattern_length - position + next_position;
        } else {
            total_distance += next_position - position;
        }
        position = next_position;
    }

    println!("Total distance traveled: {}", total_distance);
}
