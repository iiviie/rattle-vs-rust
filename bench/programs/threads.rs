//! Four threads: independent work, then a contended lock, then a contended atomic.
mod harness;
use harness::Random;
use std::sync::atomic::{AtomicU64, Ordering};
use std::sync::{Arc, Mutex};
use std::thread;

fn main() {
    harness::run("threads", || {
        let locked = Arc::new(Mutex::new(0u64));
        let atomic = Arc::new(AtomicU64::new(0));
        let mut handles = Vec::new();
        for id in 0..4u64 {
            let (locked, atomic) = (locked.clone(), atomic.clone());
            handles.push(thread::spawn(move || {
                let mut random = Random::new(id);
                let mut sum = 0u64;
                for _ in 0..10_000_000u32 { sum = sum.wrapping_add(random.next()); }
                for _ in 0..100_000u32 { *locked.lock().unwrap() += 1; }
                for _ in 0..500_000u32 { atomic.fetch_add(1, Ordering::SeqCst); }
                sum
            }));
        }
        let mut sum = 0u64;
        for handle in handles { sum = sum.wrapping_add(handle.join().unwrap()); }
        let held = *locked.lock().unwrap();
        sum ^ held ^ atomic.load(Ordering::SeqCst)
    });
}
