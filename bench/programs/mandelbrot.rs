//! A tight scalar floating point loop with an unpredictable exit.
mod harness;

fn main() {
    harness::run("mandelbrot", || {
        let (n, limit) = (600usize, 200u32);
        let mut sum = 0u64;
        for row in 0..n {
            for column in 0..n {
                let cr = 2.0 * column as f64 / n as f64 - 1.5;
                let ci = 2.0 * row as f64 / n as f64 - 1.0;
                let (mut zr, mut zi, mut steps) = (0.0f64, 0.0f64, 0u32);
                while steps < limit && zr * zr + zi * zi <= 4.0 {
                    let next = zr * zr - zi * zi + cr;
                    zi = 2.0 * zr * zi + ci;
                    zr = next;
                    steps += 1;
                }
                sum += steps as u64;
            }
        }
        sum
    });
}
