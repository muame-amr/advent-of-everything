use std::collections::HashMap;

pub fn solve(program: &str) {
    // TODO: Starting at a red ('r') waypoint in the repeating pattern "roygbv...",
    // calculate the total distance the robot travels following each color in `program`.
    // Each step moves to the very next waypoint of that color (distance 1..=6).
    //
    // Examples:
    //   "obbvb"  -> 16
    //   "roygbv" -> 11
    //   "vbgyor" -> 30
    //   "vvvvvv" -> 35
    println!("Part 1: loaded program of length {}", program.len());
    let mut dist = 0;
    let map: HashMap<char, usize> =
        HashMap::from([('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)]);

    let mut curr = 'r';
    for point in program.trim().chars() {
        if map[&curr] < map[&point] {
            dist += map[&point] - map[&curr];
        } else {
            dist += map[&point] + 6 - map[&curr];
        }
        // println!("{} -> {} : {}", curr, point, dist);
        curr = point;
    }

    println!("{}", dist);
}
