//! Renders a frame by tracing paths through a small scene of spheres, on four threads.
//! With a second argument it writes the picture there.
mod harness;
use harness::Random;
use std::io::Write;
use std::sync::Arc;
use std::thread;

#[derive(Clone, Copy)]
struct V(f64, f64, f64);
impl V {
    fn add(self, o: V) -> V { V(self.0 + o.0, self.1 + o.1, self.2 + o.2) }
    fn sub(self, o: V) -> V { V(self.0 - o.0, self.1 - o.1, self.2 - o.2) }
    fn scale(self, k: f64) -> V { V(self.0 * k, self.1 * k, self.2 * k) }
    fn times(self, o: V) -> V { V(self.0 * o.0, self.1 * o.1, self.2 * o.2) }
    fn dot(self, o: V) -> f64 { self.0 * o.0 + self.1 * o.1 + self.2 * o.2 }
    fn unit(self) -> V { self.scale(1.0 / self.dot(self).sqrt()) }
}

#[derive(Clone, Copy, PartialEq)]
enum Surface { Matte, Mirror, Light }
struct Sphere { center: V, radius: f64, color: V, surface: Surface }

fn scene() -> Vec<Sphere> {
    let mut all = vec![
        Sphere { center: V(0.0, -1000.0, 0.0), radius: 1000.0, color: V(0.6, 0.6, 0.6), surface: Surface::Matte },
        Sphere { center: V(0.0, 1.0, 0.0), radius: 1.0, color: V(0.9, 0.9, 0.9), surface: Surface::Mirror },
        Sphere { center: V(0.0, 9.0, 2.0), radius: 3.0, color: V(5.0, 4.6, 4.0), surface: Surface::Light },
    ];
    let mut random = Random::new(5);
    for i in 0..32u32 {
        let (x, z) = ((i % 8) as f64 * 1.1 - 3.9, (i / 8) as f64 * 1.3 - 2.6);
        let color = V(0.2 + 0.8 * random.unit(), 0.2 + 0.8 * random.unit(), 0.2 + 0.8 * random.unit());
        let surface = if i % 5 == 0 { Surface::Mirror } else { Surface::Matte };
        all.push(Sphere { center: V(x, 0.3, z + 1.5), radius: 0.3, color, surface });
    }
    all
}

fn hit(scene: &[Sphere], from: V, along: V) -> Option<(f64, usize)> {
    let mut best = None;
    let mut nearest = 1e30;
    for (i, sphere) in scene.iter().enumerate() {
        let offset = from.sub(sphere.center);
        let b = offset.dot(along);
        let c = offset.dot(offset) - sphere.radius * sphere.radius;
        let inside = b * b - c;
        if inside <= 0.0 { continue; }
        let root = inside.sqrt();
        let mut t = -b - root;
        if t < 1e-4 { t = -b + root; }
        if t > 1e-4 && t < nearest {
            nearest = t;
            best = Some((t, i));
        }
    }
    best
}

fn on_sphere(random: &mut Random) -> V {
    loop {
        let v = V(random.unit() * 2.0 - 1.0, random.unit() * 2.0 - 1.0, random.unit() * 2.0 - 1.0);
        let square = v.dot(v);
        if square > 1e-6 && square <= 1.0 { return v.scale(1.0 / square.sqrt()); }
    }
}

fn trace(scene: &[Sphere], mut from: V, mut along: V, random: &mut Random) -> V {
    let (mut light, mut weight) = (V(0.0, 0.0, 0.0), V(1.0, 1.0, 1.0));
    for _ in 0..6 {
        let Some((t, i)) = hit(scene, from, along) else {
            let up = 0.5 * (along.1 + 1.0);
            return light.add(weight.times(V(0.25, 0.3, 0.4).scale(up)));
        };
        let sphere = &scene[i];
        let point = from.add(along.scale(t));
        let normal = point.sub(sphere.center).scale(1.0 / sphere.radius);
        if sphere.surface == Surface::Light { return light.add(weight.times(sphere.color)); }
        weight = weight.times(sphere.color);
        along = if sphere.surface == Surface::Mirror {
            along.sub(normal.scale(2.0 * along.dot(normal))).unit()
        } else {
            let way = normal.add(on_sphere(random));
            if way.dot(way) < 1e-9 { normal } else { way.unit() }
        };
        from = point;
        light = light.add(V(0.0, 0.0, 0.0));
    }
    light
}

fn byte(x: f64) -> u8 {
    let root = if x > 0.0 { x.sqrt() } else { 0.0 };
    if root >= 1.0 { 255 } else { (root * 255.0) as u8 }
}

fn render(width: usize, height: usize, samples: u32, threads: usize) -> Vec<u8> {
    let scene = Arc::new(scene());
    let mut handles = Vec::new();
    for id in 0..threads {
        let scene = scene.clone();
        handles.push(thread::spawn(move || {
            let mut rows: Vec<(usize, Vec<u8>)> = Vec::new();
            let mut y = id;
            while y < height {
                let mut random = Random::new(y as u64 * 7919 + 1);
                let mut row = Vec::with_capacity(width * 3);
                for x in 0..width {
                    let mut sum = V(0.0, 0.0, 0.0);
                    for _ in 0..samples {
                        let u = (x as f64 + random.unit() - width as f64 / 2.0) / height as f64;
                        let v = (height as f64 / 2.0 - y as f64 - random.unit()) / height as f64;
                        sum = sum.add(trace(&scene, V(0.0, 2.2, 8.0), V(u, v - 0.12, -1.1).unit(), &mut random));
                    }
                    let mean = sum.scale(1.0 / samples as f64);
                    row.push(byte(mean.0));
                    row.push(byte(mean.1));
                    row.push(byte(mean.2));
                }
                rows.push((y, row));
                y += threads;
            }
            rows
        }));
    }
    let mut picture = vec![0u8; width * height * 3];
    for handle in handles {
        for (y, row) in handle.join().unwrap() {
            picture[y * width * 3..(y + 1) * width * 3].copy_from_slice(&row);
        }
    }
    picture
}

fn main() {
    let (width, height) = (320usize, 180usize);
    harness::run("pathtrace", || {
        let mut sum = 0;
        for &byte in render(width, height, 8, 4).iter() { sum = harness::mix(sum, byte as u64); }
        sum
    });
    if let Some(path) = std::env::args().nth(2) {
        let mut file = std::fs::File::create(path).unwrap();
        file.write_all(format!("P6\n{} {}\n255\n", width * 2, height * 2).as_bytes()).unwrap();
        file.write_all(&render(width * 2, height * 2, 64, 4)).unwrap();
    }
}
