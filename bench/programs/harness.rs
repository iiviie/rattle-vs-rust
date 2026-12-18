//! Shared by every program here. Prints `NAME NANOSECONDS CHECKSUM` for each sample.
use std::time::Instant;

pub fn run<F: FnMut() -> u64>(name: &str, mut work: F) {
    let samples: usize = match std::env::args().nth(1) {
        Some(text) => text.parse().unwrap(),
        None => 5,
    };
    for _ in 0..samples {
        let start = Instant::now();
        let sum = std::hint::black_box(work());
        let time = start.elapsed().as_nanos() as u64;
        println!("{name} {time} {sum}");
    }
}

/// SplitMix64, so that both languages see the same data.
pub struct Random {
    state: u64,
}

impl Random {
    pub fn new(seed: u64) -> Random {
        Random { state: seed }
    }

    pub fn next(&mut self) -> u64 {
        self.state = self.state.wrapping_add(0x9E37_79B9_7F4A_7C15);
        let mut z = self.state;
        z = (z ^ (z >> 30)).wrapping_mul(0xBF58_476D_1CE4_E5B9);
        z = (z ^ (z >> 27)).wrapping_mul(0x94D0_49BB_1331_11EB);
        z ^ (z >> 31)
    }

    pub fn below(&mut self, bound: u64) -> u64 {
        self.next() % bound
    }

    pub fn unit(&mut self) -> f64 {
        (self.next() >> 11) as f64 / 9007199254740992.0
    }
}

pub fn mix(sum: u64, value: u64) -> u64 {
    (sum ^ value).wrapping_mul(0x0000_0100_0000_01B3).rotate_left(5)
}
