mod part1;
mod part2;

use std::fs;
use std::time::Instant;

fn main() {
    let start = Instant::now();

    let content = fs::read_to_string("test.in").expect("failed to read input file");
    let program = content.trim();

    part1::solve(program);
    part2::solve(program);

    println!("Execution time: {:?}", start.elapsed());
}
