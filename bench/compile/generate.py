#!/usr/bin/env python3
"""generate.py FOLDER MODULES: writes a program of about 100 lines a module, which both compilers accept.

Each module has what application code has: structs, an enum, a trait with two impls, generics, closures,
iterators, strings and a map. The program prints one checksum, so that a build can be checked by running it.
"""
import os, sys

MODULE = '''//! Module {n}.
use crate::common::{{mix, Describe}};
use std::collections::HashMap;

#[derive(Clone, Debug, PartialEq)]
pub enum State{n} {{
    Idle,
    Busy(u64),
    Failed {{ code: u32, reason: String }},
}}

#[derive(Clone, Debug)]
pub struct Order{n} {{
    pub id: u64,
    pub label: String,
    pub lines: Vec<Line{n}>,
    pub state: State{n},
}}

#[derive(Clone, Debug)]
pub struct Line{n} {{
    pub price: u64,
    pub count: u64,
}}

impl Line{n} {{
    pub fn total(&self) -> u64 {{
        let base = self.price * self.count;
        if self.count > {a} {{ base - base / 10 }} else {{ base }}
    }}
}}

impl Describe for Line{n} {{
    fn describe(&self) -> String {{
        format!("{{}} at {{}}", self.count, self.price)
    }}
    fn weight(&self) -> u64 {{
        self.count * {b}
    }}
}}

impl Describe for Order{n} {{
    fn describe(&self) -> String {{
        let mut out = format!("order {{}} ({{}})", self.id, self.label);
        for line in self.lines.iter() {{
            out.push_str(", ");
            out.push_str(&line.describe());
        }}
        out
    }}
    fn weight(&self) -> u64 {{
        self.lines.iter().map(|line| line.weight()).sum()
    }}
}}

impl Order{n} {{
    pub fn new(id: u64) -> Order{n} {{
        let lines = (0..(id % 5 + 1)).map(|i| Line{n} {{ price: i * {c} + 3, count: id % 17 + i }}).collect();
        Order{n} {{ id, label: format!("item-{{}}", id * {a}), lines, state: State{n}::Idle }}
    }}

    pub fn total(&self) -> u64 {{
        self.lines.iter().map(|line| line.total()).sum()
    }}

    pub fn step(&mut self) -> Result<u64, String> {{
        let next = match &self.state {{
            State{n}::Idle => State{n}::Busy(self.total()),
            State{n}::Busy(amount) if *amount % {b} == 0 => State{n}::Failed {{ code: {n}, reason: self.describe() }},
            State{n}::Busy(amount) => State{n}::Busy(*amount / 2),
            State{n}::Failed {{ code, reason }} => return Err(format!("{{}}: {{}}", code, reason)),
        }};
        self.state = next;
        Ok(self.lines.len() as u64)
    }}
}}

fn largest<T: Describe, F: Fn(&T) -> bool>(items: &[T], keep: F) -> Option<&T> {{
    let mut best: Option<&T> = None;
    for item in items.iter() {{
        if !keep(item) {{ continue; }}
        match best {{
            Some(other) if other.weight() >= item.weight() => {{}}
            _ => best = Some(item),
        }}
    }}
    best
}}

pub fn run(seed: u64) -> u64 {{
    let mut orders: Vec<Order{n}> = (0..{c}).map(|i| Order{n}::new(i + seed % 100)).collect();
    let mut groups: HashMap<u64, u64> = HashMap::new();
    let mut sum = seed % 1000 + EDIT;
    for order in orders.iter_mut() {{
        for _ in 0..3 {{
            match order.step() {{
                Ok(count) => sum = mix(sum, count),
                Err(text) => sum = mix(sum, text.len() as u64),
            }}
        }}
        *groups.entry(order.id % 7).or_insert(0) += order.total();
    }}
    for key in 0..7 {{ sum = mix(sum, groups.get(&key).copied().unwrap_or(0)); }}
    if let Some(order) = largest(&orders, |order| order.id % 2 == 0) {{ sum = mix(sum, order.describe().len() as u64); }}
    sum
}}

const EDIT: u64 = 0;
'''

COMMON = '''pub trait Describe {
    fn describe(&self) -> String;
    fn weight(&self) -> u64;
}

pub fn mix(sum: u64, value: u64) -> u64 {
    (sum ^ value).wrapping_mul(0x0000_0100_0000_01B3).rotate_left(5)
}
'''

def main():
    folder, count = sys.argv[1], int(sys.argv[2])
    src = os.path.join(folder, "src")
    os.makedirs(src, exist_ok=True)
    lines = 0
    def write(name, text):
        nonlocal lines
        lines += text.count("\n")
        with open(os.path.join(src, name), "w") as f: f.write(text)
    for n in range(count):
        write(f"m{n}.rs", MODULE.format(n=n, a=n % 7 + 5, b=n % 5 + 2, c=n % 11 + 20))
    write("common.rs", COMMON)
    write("main.rs", "mod common;\n" + "".join(f"mod m{n};\n" for n in range(count)) +
          "\nfn main() {\n    let mut sum = 1u64;\n" + "".join(f"    sum = common::mix(sum, m{n}::run(sum));\n" for n in range(count)) + '    println!("{}", sum);\n}\n')
    with open(os.path.join(folder, "Cargo.toml"), "w") as f:
        f.write('[package]\nname = "app"\nversion = "0.0.0"\nedition = "2024"\n\n[workspace]\n')
    print(lines)

main()
