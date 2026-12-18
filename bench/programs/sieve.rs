//! Strided writes over a large byte array.
mod harness;

fn main() {
    harness::run("sieve", || {
        let n = 10_000_000usize;
        let mut composite = vec![false; n + 1];
        let mut i = 2;
        while i * i <= n {
            if !composite[i] {
                let mut j = i * i;
                while j <= n {
                    composite[j] = true;
                    j += i;
                }
            }
            i += 1;
        }
        let mut count = 0u64;
        for i in 2..=n { if !composite[i] { count += 1; } }
        count
    });
}
