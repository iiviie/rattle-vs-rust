//! Floating point on a small fixed array of structs.
mod harness;

#[derive(Clone, Copy)]
struct Body { p: [f64; 3], v: [f64; 3], m: f64 }

const SOLAR_MASS: f64 = 39.47841760435743;
const YEAR: f64 = 365.24;

fn body(p: [f64; 3], v: [f64; 3], m: f64) -> Body {
    Body { p, v: [v[0] * YEAR, v[1] * YEAR, v[2] * YEAR], m: m * SOLAR_MASS }
}

fn bodies() -> [Body; 5] {
    let mut all = [
        body([0.0, 0.0, 0.0], [0.0, 0.0, 0.0], 1.0),
        body([4.84143144246472090, -1.16032004402742839, -0.103622044471123109], [0.00166007664274403694, 0.00769901118419740425, -0.0000690460016972063023], 0.000954791938424326609),
        body([8.34336671824457987, 4.12479856412430479, -0.403523417114321381], [-0.00276742510726411831, 0.00499852801234917238, 0.0000230417297573763929], 0.000285885980666130812),
        body([12.8943695621391310, -15.1111514016986312, -0.223307578892655734], [0.00296460137564761618, 0.00237847173959480950, -0.0000296589568540237556], 0.0000436624404335156298),
        body([15.3796971148509165, -25.9193146099879641, 0.179258772950371181], [0.00268067772490389322, 0.00162824170038242295, -0.0000951592254519715870], 0.0000515138902046611451),
    ];
    let mut momentum = [0.0; 3];
    for b in all.iter() {
        for k in 0..3 { momentum[k] += b.v[k] * b.m; }
    }
    for k in 0..3 { all[0].v[k] = -momentum[k] / SOLAR_MASS; }
    all
}

fn advance(all: &mut [Body; 5], dt: f64) {
    for i in 0..5 {
        for j in (i + 1)..5 {
            let d = [all[i].p[0] - all[j].p[0], all[i].p[1] - all[j].p[1], all[i].p[2] - all[j].p[2]];
            let square = d[0] * d[0] + d[1] * d[1] + d[2] * d[2];
            let magnitude = dt / (square * square.sqrt());
            let (mi, mj) = (all[i].m * magnitude, all[j].m * magnitude);
            for k in 0..3 {
                all[i].v[k] -= d[k] * mj;
                all[j].v[k] += d[k] * mi;
            }
        }
    }
    for b in all.iter_mut() {
        for k in 0..3 { b.p[k] += dt * b.v[k]; }
    }
}

fn energy(all: &[Body; 5]) -> f64 {
    let mut e = 0.0;
    for i in 0..5 {
        let b = all[i];
        e += 0.5 * b.m * (b.v[0] * b.v[0] + b.v[1] * b.v[1] + b.v[2] * b.v[2]);
        for j in (i + 1)..5 {
            let c = all[j];
            let d = [b.p[0] - c.p[0], b.p[1] - c.p[1], b.p[2] - c.p[2]];
            e -= b.m * c.m / (d[0] * d[0] + d[1] * d[1] + d[2] * d[2]).sqrt();
        }
    }
    e
}

fn main() {
    harness::run("nbody", || {
        let mut all = bodies();
        for _ in 0..1_000_000 { advance(&mut all, 0.01); }
        energy(&all).to_bits()
    });
}
