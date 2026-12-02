use std::collections::HashMap;
use std::fs::read_to_string;

fn main() {
    let waypoints: HashMap<char, i32> = "roygbv".chars().enumerate().map(|(i, waypoint)| (waypoint, 1 + i as i32)).collect();
    let pattern_length = waypoints.len() as i32;
    let mut program: Vec<char> = read_to_string("input.txt").expect("could not read input file").trim().chars().collect();

    // Reorder program to always use the maximum distance between steps. This is effectively the
    // same as going the full distance to the next instance of the same color waypoint or going "one
    // step back" when switching between colors.
    let mut max_distance_order = HashMap::from([('r', 0)]);
    for (i, c) in "oygbv".chars().rev().enumerate() {
        max_distance_order.insert(c, 1 + i as i32);
    }
    program.sort_by(|a, b| max_distance_order.get(a).unwrap().cmp(max_distance_order.get(b).unwrap()));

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
