//! A loop that LLVM vectorizes.
mod harness;
use harness::Random;

fn main() {
    let n = 384usize;
    let mut random = Random::new(7);
    let a: Vec<f64> = (0..n * n).map(|_| random.unit()).collect();
    let b: Vec<f64> = (0..n * n).map(|_| random.unit()).collect();
    harness::run("matmul", || {
        let mut c = vec![0.0f64; n * n];
        for i in 0..n {
            let row = &mut c[i * n..(i + 1) * n];
            for k in 0..n {
                let scale = a[i * n + k];
                let other = &b[k * n..(k + 1) * n];
                for j in 0..n { row[j] += scale * other[j]; }
            }
        }
        let mut sum = 0;
        for &x in c.iter() { sum = harness::mix(sum, x.to_bits()); }
        sum
    });
}
