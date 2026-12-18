//! Front end on the server: 20 renders of a page with 2,000 rows.
mod harness;
mod page;

fn main() {
    let users = page::users(2000);
    harness::run("ssr", || {
        let mut sum = 0;
        for _ in 0..20 {
            let html = page::page("Users & scores", &users);
            sum = harness::mix(sum, html.len() as u64);
            for &byte in html.as_bytes().iter().step_by(499) { sum = harness::mix(sum, byte as u64); }
        }
        sum
    });
}
