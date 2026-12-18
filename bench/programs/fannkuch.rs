//! Integer work on small arrays, with many bounds checks.
mod harness;

fn fannkuch(n: usize) -> (i64, usize) {
    let mut first: Vec<usize> = (0..n).collect();
    let mut perm = vec![0usize; n];
    let mut count = vec![0usize; n];
    let (mut most, mut sum, mut r, mut even) = (0usize, 0i64, n, true);
    loop {
        while r != 1 {
            count[r - 1] = r;
            r -= 1;
        }
        for i in 0..n { perm[i] = first[i]; }
        let mut flips = 0;
        loop {
            let k = perm[0];
            if k == 0 { break; }
            let (mut i, mut j) = (0, k);
            while i < j {
                let held = perm[i];
                perm[i] = perm[j];
                perm[j] = held;
                i += 1;
                j -= 1;
            }
            flips += 1;
        }
        if flips > most { most = flips; }
        if even { sum += flips as i64; } else { sum -= flips as i64; }
        loop {
            if r == n { return (sum, most); }
            let head = first[0];
            for i in 0..r { first[i] = first[i + 1]; }
            first[r] = head;
            count[r] -= 1;
            if count[r] > 0 { break; }
            r += 1;
        }
        even = !even;
    }
}

fn main() {
    harness::run("fannkuch", || {
        let (sum, most) = fannkuch(9);
        sum as u64 * 100 + most as u64
    });
}
