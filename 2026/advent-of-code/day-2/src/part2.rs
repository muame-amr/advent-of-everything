use std::collections::HashMap;

pub fn solve(program: &str) {
    // TODO: Implement Part 2 once unlocked.
    println!("Part 2: loaded program of length {}", program.len());
    let mut counts: HashMap<char, usize> = HashMap::new();
    for point in program.trim().chars() {
        *counts.entry(point).or_insert(0) += 1;
    }

    let mut sorted = String::new();
    for ch in "rvbgyo".chars() {
        let count = counts.get(&ch).copied().unwrap_or(0);
        for _ in 0..count {
            sorted.push(ch);
        }
    }

    let map: HashMap<char, usize> =
        HashMap::from([('r', 0), ('o', 1), ('y', 2), ('g', 3), ('b', 4), ('v', 5)]);
    let mut dist = 0;
    let mut curr = 'r';
    for point in sorted.trim().chars() {
        if map[&curr] < map[&point] {
            dist += map[&point] - map[&curr];
        } else {
            dist += map[&point] + 6 - map[&curr];
        }
        curr = point;
    }

    println!("{}", dist);
}
