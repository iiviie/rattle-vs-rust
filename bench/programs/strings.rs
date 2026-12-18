//! Formatting, splitting, parsing and counting words.
mod harness;
use harness::Random;
use std::collections::HashMap;

fn main() {
    let words = ["alpha", "beta", "gamma", "delta", "epsilon", "zeta", "eta", "theta", "iota", "kappa"];
    harness::run("strings", || {
        let mut random = Random::new(23);
        let mut text = String::new();
        for line in 0..40_000u64 {
            let word = words[random.below(10) as usize];
            text.push_str(&format!("{} {} {}\n", line, word, random.below(1000)));
        }
        let mut totals: HashMap<String, u64> = HashMap::new();
        for line in text.lines() {
            let mut parts = line.split(' ');
            let _number = parts.next();
            let word = parts.next().unwrap();
            let amount: u64 = parts.next().unwrap().parse().unwrap();
            *totals.entry(word.to_string()).or_insert(0) += amount;
        }
        let mut sum = text.len() as u64;
        for word in words.iter() { sum = harness::mix(sum, totals[*word]); }
        sum
    });
}
