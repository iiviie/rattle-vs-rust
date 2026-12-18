//! Floating point over slices, with a division in the inner loop.
mod harness;

fn a(i: usize, j: usize) -> f64 {
    1.0 / (((i + j) * (i + j + 1) / 2 + i + 1) as f64)
}

fn times(v: &[f64], out: &mut [f64]) {
    for i in 0..v.len() {
        let mut sum = 0.0;
        for j in 0..v.len() { sum += a(i, j) * v[j]; }
        out[i] = sum;
    }
}

fn times_transposed(v: &[f64], out: &mut [f64]) {
    for i in 0..v.len() {
        let mut sum = 0.0;
        for j in 0..v.len() { sum += a(j, i) * v[j]; }
        out[i] = sum;
    }
}

fn main() {
    harness::run("spectral", || {
        let n = 1000;
        let (mut u, mut v, mut t) = (vec![1.0; n], vec![0.0; n], vec![0.0; n]);
        for _ in 0..10 {
            times(&u, &mut t);
            times_transposed(&t, &mut v);
            times(&v, &mut t);
            times_transposed(&t, &mut u);
        }
        let (mut uv, mut vv) = (0.0, 0.0);
        for i in 0..n {
            uv += u[i] * v[i];
            vv += v[i] * v[i];
        }
        (uv / vv).sqrt().to_bits()
    });
}
