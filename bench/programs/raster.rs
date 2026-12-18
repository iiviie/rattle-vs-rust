//! Software 3D, as a game without a GPU would do it: transform, clip by bounds, depth test and shade.
//! One sample is 30 frames at 1280x720, on one thread.
mod harness;

const W: usize = 1280;
const H: usize = 720;

fn edge(a: (f64, f64), b: (f64, f64), p: (f64, f64)) -> f64 {
    (b.0 - a.0) * (p.1 - a.1) - (b.1 - a.1) * (p.0 - a.0)
}

fn fill(color: &mut [u32], depth: &mut [f32], t: &[[f64; 3]; 3], shade: u32) -> u64 {
    let (a, b, c) = ((t[0][0], t[0][1]), (t[1][0], t[1][1]), (t[2][0], t[2][1]));
    let area = edge(a, b, c);
    if area <= 0.0 { return 0; }
    let low_x = a.0.min(b.0).min(c.0).max(0.0) as usize;
    let low_y = a.1.min(b.1).min(c.1).max(0.0) as usize;
    let high_x = (a.0.max(b.0).max(c.0) as usize).min(W - 1);
    let high_y = (a.1.max(b.1).max(c.1) as usize).min(H - 1);
    let mut drawn = 0;
    let mut y = low_y;
    while y <= high_y {
        let mut x = low_x;
        while x <= high_x {
            let p = (x as f64 + 0.5, y as f64 + 0.5);
            let (u, v, w) = (edge(b, c, p), edge(c, a, p), edge(a, b, p));
            if u >= 0.0 && v >= 0.0 && w >= 0.0 {
                let z = ((u * t[0][2] + v * t[1][2] + w * t[2][2]) / area) as f32;
                let at = y * W + x;
                if z < depth[at] {
                    depth[at] = z;
                    color[at] = shade;
                    drawn += 1;
                }
            }
            x += 1;
        }
        y += 1;
    }
    drawn
}

fn main() {
    let side = 80usize;
    let mut color = vec![0u32; W * H];
    let mut depth = vec![0f32; W * H];
    harness::run("raster", || {
        let mut sum = 0u64;
        let (mut s, mut c) = (0.0f64, 1.0f64);
        for _ in 0..30 {
            // One step of rotation, with no call to a library's sine.
            let (ds, dc) = (0.0499791692706783, 0.9987502603949663);
            let next = s * dc + c * ds;
            c = c * dc - s * ds;
            s = next;
            for x in color.iter_mut() { *x = 0x202028; }
            for x in depth.iter_mut() { *x = 1e9; }
            let mut points = Vec::with_capacity((side + 1) * (side + 1));
            for i in 0..=side {
                for j in 0..=side {
                    let (x, z) = (i as f64 / side as f64 * 4.0 - 2.0, j as f64 / side as f64 * 4.0 - 2.0);
                    let y = 0.9 / (1.0 + 2.0 * (x * x + z * z)) - 0.3;
                    let (rx, rz) = (x * c - z * s, x * s + z * c + 5.0);
                    let k = 900.0 / rz;
                    points.push([W as f64 / 2.0 + rx * k, H as f64 / 2.0 - (y - 0.45 * (rz - 5.0) * 0.5) * k, rz]);
                }
            }
            for i in 0..side {
                for j in 0..side {
                    let at = i * (side + 1) + j;
                    let (p, q, r, t) = (points[at], points[at + 1], points[at + side + 1], points[at + side + 2]);
                    let shade = ((i * 3) as u32) << 16 | ((j * 3) as u32) << 8 | 0x60;
                    sum += fill(&mut color, &mut depth, &[p, q, r], shade) + fill(&mut color, &mut depth, &[r, q, p], shade);
                    sum += fill(&mut color, &mut depth, &[q, t, r], shade) + fill(&mut color, &mut depth, &[r, t, q], shade);
                }
            }
            for at in (0..W * H).step_by(1009) { sum = harness::mix(sum, color[at] as u64); }
        }
        sum
    });
    if let Some(path) = std::env::args().nth(2) {
        let mut bytes = format!("P6\n{W} {H}\n255\n").into_bytes();
        for &x in color.iter() {
            bytes.push((x >> 16) as u8);
            bytes.push((x >> 8) as u8);
            bytes.push(x as u8);
        }
        std::fs::write(path, bytes).unwrap();
    }
}
