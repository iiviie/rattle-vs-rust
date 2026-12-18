//! Many small allocations and frees.
mod harness;

struct Node { left: Option<Box<Node>>, right: Option<Box<Node>> }

fn build(depth: u32) -> Option<Box<Node>> {
    if depth == 0 { return Some(Box::new(Node { left: None, right: None })); }
    Some(Box::new(Node { left: build(depth - 1), right: build(depth - 1) }))
}

fn count(node: &Option<Box<Node>>) -> u64 {
    match node {
        None => 0,
        Some(inner) => 1 + count(&inner.left) + count(&inner.right),
    }
}

fn main() {
    harness::run("trees", || {
        let long = build(18);
        let mut sum = 0;
        for depth in [4u32, 8, 12, 16] {
            for _ in 0..(1u32 << (16 - depth)) { sum += count(&build(depth)); }
        }
        sum + count(&long)
    });
}
