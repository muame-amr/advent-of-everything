mod part1;
mod part2;

use std::fs;
use std::time::Instant;

fn main() {
    let start = Instant::now();

    let content = fs::read_to_string("test.in").expect("failed to read input file");
    let ids: Vec<u64> = content
        .split_whitespace()
        .map(|s| s.parse::<u64>().expect("invalid integer"))
        .collect();

    part1::solve(&ids);
    part2::solve(&ids);

    println!("Execution time: {:?}", start.elapsed());
}
