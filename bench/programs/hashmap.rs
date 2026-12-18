//! Each language's own HashMap, with its default hasher.
mod harness;
use harness::Random;
use std::collections::HashMap;

fn main() {
    let mut random = Random::new(17);
    let keys: Vec<u64> = (0..1_000_000).map(|_| random.below(500_000)).collect();
    harness::run("hashmap", || {
        let mut counts: HashMap<u64, u64> = HashMap::new();
        for &key in keys.iter() { *counts.entry(key).or_insert(0) += 1; }
        let mut hits = 0u64;
        for key in 0..1_000_000u64 {
            if let Some(count) = counts.get(&key) { hits += count * (key % 7); }
        }
        for key in 0..250_000u64 { counts.remove(&key); }
        hits * 1_000_000 + counts.len() as u64
    });
}
