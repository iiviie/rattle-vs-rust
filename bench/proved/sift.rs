//! The crate `sift` as Rust has it, with the test that a hurried author might write.
pub fn small(items: &[u32], limit: u32) -> Vec<u32> {
    let mut kept = Vec::new();
    for &x in items {
        if x < limit {
            kept.push(x);
        }
    }
    kept
}

pub fn find(items: &[u32], key: u32) -> Option<usize> {
    let mut i = 0;
    while i < items.len() {
        if items[i] == key {
            return Some(i);
        }
        i += 1;
    }
    None
}

fn main() {
    assert_eq!(small(&[5, 1, 9, 2], 4), [1, 2]);
    assert_eq!(find(&[5, 1, 9, 2], 5), Some(0));
    assert_eq!(find(&[5, 1, 9, 2], 9), Some(2));
    println!("tests pass");
    if std::env::args().nth(1).is_none() { return; }
    // What the tests missed.
    let right = small(&[4, 3], 4) == [3] && find(&[5, 1, 9, 2], 1) == Some(1) && find(&[5, 1], 7).is_none();
    println!("{}", if right { "right" } else { "wrong answer" });
}
