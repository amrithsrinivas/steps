//! Nominal transverse collision checks. Symmetry reduces the complete cycle
//! to one mesh pitch or one traversal of the roller envelope in the disc frame.
use super::*;
use std::f64::consts::TAU;

#[derive(Debug, Clone, Copy)]
pub struct Clearance {
    pub gap: f64,
    pub input_deg: f64,
    pub feature: &'static str,
}
impl Clearance {
    pub fn conflict(self) -> Option<String> {
        (self.gap < -0.001).then(|| {
            format!(
                "{} interference {:.3} mm at {:.2}° input",
                self.feature, -self.gap, self.input_deg
            )
        })
    }
}

fn dist2([x, y]: [f64; 2], a: [f64; 2], b: [f64; 2]) -> f64 {
    let (ux, uy) = (b[0] - a[0], b[1] - a[1]);
    let (dx, dy) = (x - a[0], y - a[1]);
    let t = ((dx * ux + dy * uy) / (ux * ux + uy * uy).max(1e-18)).clamp(0., 1.);
    (dx - t * ux).powi(2) + (dy - t * uy).powi(2)
}

/// Test both endpoints and refine near the closest sampled approach.
fn sweep(name: &'static str, period: f64, f: impl Fn(f64) -> f64) -> Clearance {
    let mut min = f64::INFINITY;
    let mut phase = 0.;
    let mut start = 0.;
    let mut step = period / 96.;
    for count in [96, 16, 16] {
        for i in 0..=count {
            let t = (start + i as f64 * step).rem_euclid(period);
            let gap = f(t);
            if gap < min {
                min = gap;
                phase = t
            }
        }
        start = phase - step;
        step /= 8.;
    }
    Clearance {
        gap: min,
        input_deg: phase.to_degrees(),
        feature: name,
    }
}

// Fold the point into one symmetric half of a tooth and measure the
// Euclidean distance to the linearized outline. Crossing an outward ray
// toggles material for an external gear and void for a ring.
fn tooth_distance(profile: &[[f64; 2]], step: f64, r: f64, angle: f64, internal: bool) -> f64 {
    let theta = ((angle + step * 0.5).rem_euclid(step) - step * 0.5).abs();
    let p = [r * theta.cos(), r * theta.sin()];
    let mut material = internal;
    let mut best = f64::INFINITY;
    for seg in profile.windows(2) {
        let (a, b) = (seg[0], seg[1]);
        best = best.min(dist2(p, a, b));
        if (a[1] > p[1]) != (b[1] > p[1])
            && a[0] + (b[0] - a[0]) * (p[1] - a[1]) / (b[1] - a[1]) > p[0]
        {
            material = !material
        }
    }
    if material { -best.sqrt() } else { best.sqrt() }
}
impl Reducer {
    pub fn cycle(&self, d: &Design) -> [Clearance; 2] {
        if self.family == Family::Cycloidal {
            let curve = cycloid(d, 512);
            let rollers = sweep("Disc / roller", TAU * self.ratio, |t| {
                let angle = -self.output(t);
                let x = self.pitch * angle.cos() - d.eccentric * (t + angle).cos();
                let y = self.pitch * angle.sin() - d.eccentric * (t + angle).sin();
                curve
                    .iter()
                    .zip(curve.iter().cycle().skip(1))
                    .map(|(&a, &b)| dist2([x, y], a, b))
                    .fold(f64::INFINITY, f64::min)
                    .sqrt()
                    - 2.
            });
            // Output holes and carrier rotate together. The relative orbit radius is e.
            let output = sweep("Output pin / disc", TAU, |t| {
                let p = self.pose(d, t, 0);
                4. + d.eccentric + d.relief - 4. - p.x.hypot(p.y)
            });
            return [rollers, output];
        }
        let planet = involute(d.planet, d.module_mm, d.backlash, false);
        let period = TAU / d.sun as f64 / (1. - 1. / self.ratio);
        [false, true].map(|internal| {
            let z = if internal { self.ring_teeth } else { d.sun };
            let pitch = TAU / z as f64;
            let offset = if internal && d.planet % 2 == 1 {
                pitch * 0.5
            } else {
                0.
            };
            let profile = involute(z, d.module_mm, d.backlash, internal);
            let length = profile.len() / z as usize;
            let half = &profile[length / 2..=length];
            let tip = d.module_mm * (z as f64 / 2. + if internal { -1. } else { 1. });
            let label = if internal {
                "Planet / ring"
            } else {
                "Sun / planet"
            };
            sweep(label, period, |t| {
                let p = self.pose(d, t, 0);
                let out = self.output(t);
                let (s, c) = (p.angle - out).sin_cos();
                let mut best = f64::INFINITY;
                for &[x, y] in &planet {
                    let (u, v) = (self.pitch + c * x - s * y, s * x + c * y);
                    let r2 = u * u + v * v;
                    if if internal {
                        r2 < (tip - 0.6).powi(2)
                    } else {
                        r2 > (tip + 0.6).powi(2)
                    } {
                        continue;
                    }
                    let angle = v.atan2(u) + out - if internal { offset } else { t };
                    best = best.min(tooth_distance(half, pitch, r2.sqrt(), angle, internal))
                }
                best
            })
        })
    }
}
