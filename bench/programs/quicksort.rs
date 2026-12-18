//! The same handwritten sort in both, so that only the compiler differs.
mod harness;
use harness::Random;

fn quicksort(v: &mut [u64]) {
    if v.len() <= 16 {
        for i in 1..v.len() {
            let x = v[i];
            let mut j = i;
            while j > 0 && v[j - 1] > x {
                v[j] = v[j - 1];
                j -= 1;
            }
            v[j] = x;
        }
        return;
    }
    let last = v.len() - 1;
    let (a, b, c) = (v[0], v[last / 2], v[last]);
    let pivot = if a < b { if b < c { b } else if a < c { c } else { a } } else if a < c { a } else if b < c { c } else { b };
    let (mut i, mut j) = (0usize, last);
    loop {
        while v[i] < pivot { i += 1; }
        while v[j] > pivot { j -= 1; }
        if i >= j { break; }
        v.swap(i, j);
        i += 1;
        j -= 1;
    }
    let (left, right) = v.split_at_mut(i);
    quicksort(left);
    quicksort(right);
}

fn main() {
    let mut random = Random::new(13);
    let data: Vec<u64> = (0..1_000_000).map(|_| random.next()).collect();
    harness::run("quicksort", || {
        let mut v = data.clone();
        quicksort(&mut v);
        let mut sum = 0;
        for i in 0..v.len() {
            if i > 0 && v[i - 1] > v[i] { return 0; }
            if i % 1000 == 0 { sum = harness::mix(sum, v[i]); }
        }
        sum
    });
}
