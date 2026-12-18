//! Each language's own BTreeMap: inserts, a walk in order, and removals.
mod harness;
use harness::Random;
use std::collections::BTreeMap;

fn main() {
    let mut random = Random::new(19);
    let keys: Vec<u64> = (0..300_000).map(|_| random.next()).collect();
    harness::run("btree", || {
        let mut map: BTreeMap<u64, u64> = BTreeMap::new();
        for (i, &key) in keys.iter().enumerate() { map.insert(key, i as u64); }
        let mut sum = 0;
        for (key, value) in map.iter() { sum = harness::mix(sum, *key ^ *value); }
        for &key in keys.iter().step_by(2) { map.remove(&key); }
        harness::mix(sum, map.len() as u64)
    });
}
