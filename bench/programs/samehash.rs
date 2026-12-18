//! The same work as `hashmap`, where both languages use this one hasher. By default Rust's is SipHash with random keys,
//! which resists chosen collisions, and Rattle's is a faster one with a fixed seed, which doesn't.
mod harness;
use harness::Random;
use std::collections::HashMap;
use std::hash::{BuildHasher, Hasher};

#[derive(Clone)]
struct Fold;
struct Folding { state: u64 }

impl BuildHasher for Fold {
    type Hasher = Folding;
    #[inline]
    fn build_hasher(&self) -> Folding { Folding { state: 0x243f_6a88_85a3_08d3 } }
}

impl Hasher for Folding {
    #[inline]
    fn finish(&self) -> u64 { self.state }
    #[inline]
    fn write(&mut self, bytes: &[u8]) {
        for &byte in bytes.iter() { self.write_u64(byte as u64); }
    }
    #[inline]
    fn write_u64(&mut self, word: u64) {
        let product = (self.state ^ word) as u128 * 0x9e37_79b9_7f4a_7c15u128;
        self.state = product as u64 ^ (product >> 64) as u64;
    }
}

fn main() {
    let mut random = Random::new(17);
    let keys: Vec<u64> = (0..1_000_000).map(|_| random.below(500_000)).collect();
    harness::run("samehash", || {
        let mut counts: HashMap<u64, u64, Fold> = HashMap::with_hasher(Fold);
        for &key in keys.iter() { *counts.entry(key).or_insert(0) += 1; }
        let mut hits = 0u64;
        for key in 0..1_000_000u64 {
            if let Some(count) = counts.get(&key) { hits += count * (key % 7); }
        }
        for key in 0..250_000u64 { counts.remove(&key); }
        hits * 1_000_000 + counts.len() as u64
    });
}
