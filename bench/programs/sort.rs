//! Each language's own stable sort, on random integers.
mod harness;
use harness::Random;

fn main() {
    let mut random = Random::new(11);
    let data: Vec<u64> = (0..1_000_000).map(|_| random.next()).collect();
    harness::run("sort", || {
        let mut v = data.clone();
        v.sort();
        let mut sum = 0;
        for i in (0..v.len()).step_by(1000) { sum = harness::mix(sum, v[i]); }
        sum
    });
}
