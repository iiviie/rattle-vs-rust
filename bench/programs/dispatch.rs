//! Trait objects, generics, closures and iterator chains: what an optimizer has to see through.
mod harness;

trait Shape { fn area(&self) -> f64; }
struct Circle(f64);
struct Square(f64);
struct Oblong(f64, f64);
impl Shape for Circle { fn area(&self) -> f64 { 3.141592653589793 * self.0 * self.0 } }
impl Shape for Square { fn area(&self) -> f64 { self.0 * self.0 } }
impl Shape for Oblong { fn area(&self) -> f64 { self.0 * self.1 } }

fn total<T: Shape>(shapes: &[T]) -> f64 {
    let mut sum = 0.0;
    for shape in shapes.iter() { sum += shape.area(); }
    sum
}

fn main() {
    let mut mixed: Vec<Box<dyn Shape>> = Vec::new();
    for i in 0..100_000u32 {
        let x = i as f64 * 0.5;
        match i % 3 {
            0 => mixed.push(Box::new(Circle(x))),
            1 => mixed.push(Box::new(Square(x))),
            _ => mixed.push(Box::new(Oblong(x, 2.0))),
        }
    }
    let squares: Vec<Square> = (0..100_000u32).map(|i| Square(i as f64)).collect();
    let numbers: Vec<u64> = (0..100_000u64).collect();
    harness::run("dispatch", || {
        let mut sum = 0u64;
        for round in 0..100u64 {
            let mut dynamic = 0.0;
            for shape in mixed.iter() { dynamic += shape.area(); }
            let chained: u64 = numbers.iter().map(|x| x * round).filter(|x| x % 3 == 0).map(|x| x >> 1).sum();
            sum = harness::mix(sum, dynamic.to_bits() ^ total(&squares).to_bits() ^ chained);
        }
        sum
    });
}
