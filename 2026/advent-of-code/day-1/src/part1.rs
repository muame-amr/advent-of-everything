use std::collections::HashMap;

pub fn solve(ids: &[u64]) {
    // TODO: Find the three most common IDs and multiply them together.
    println!("Part 1: loaded {} IDs", ids.len());

    let mut counts: HashMap<u64, usize> = HashMap::new();
    let mut buckets: Vec<Vec<u64>> = vec![Vec::new(); ids.len() + 1];
    let mut results: Vec<u64> = vec![];

    for &id in ids {
        *counts.entry(id).or_insert(0) += 1;
    }

    for (&id, &freq) in &counts {
        buckets[freq].push(id);
    }

    let k = 3;
    for bucket in buckets.iter_mut().rev() {
        if !bucket.is_empty() {
            results.append(bucket);
            if results.len() >= k {
                results.truncate(k);
                break;
            }
        }
    }

    let answer: u64 = results.iter().product();
    println!("{:?} -> {}", results, answer);
}
