use super::*;
use std::f64::consts::{PI, TAU};

#[derive(Clone, Debug)]
pub struct Reducer {
    pub family: Family,
    pub ratio: f64,
    pub direction: f64,
    pub outer: f64,
    pub width: f64,
    pub pitch: f64,
    pub output_pitch: f64,
    pub ring_teeth: u32,
    pub count: u32,
    pub eff: f64,
    pub drag: f64,
    pub mass: f64,
    pub inertia: f64,
    pub capacity: f64,
    pub pin_limit: f64,
}
#[derive(Clone, Copy, Debug, Default)]
pub struct Pose {
    pub x: f64,
    pub y: f64,
    pub angle: f64,
}
impl Reducer {
    pub fn new(d: &Design) -> Self {
        let family = d.family;
        match family {
            Family::Planetary => {
                let (s, p, n, m, w) = (
                    d.sun as f64,
                    d.planet as f64,
                    d.planets as f64,
                    d.module_mm,
                    d.face,
                );
                let ring_teeth = d.sun + 2 * d.planet;
                let ratio = 1. + ring_teeth as f64 / s;
                let pitch = (s + p) * m / 2.;
                let outer = ring_teeth as f64 * m + 9.;
                let radius = m * s / 2.;
                let planet_r = m * p / 2.;
                let vol = (PI
                    * (radius.powi(2) - 16.
                        + n * (planet_r.powi(2) - 121.)
                        + (outer / 2.).powi(2)
                        - (m * ring_teeth as f64 / 2.).powi(2))
                    * w)
                    .max(1.);
                let mass = vol * 7.85e-6 + n * 0.018;
                // Simplified Lewis screen, 115 MPa allowable bending, 1.5 load factor.
                let capacity = 115. * w * m * (0.484 - 2.87 / s) * n * radius * MM * ratio / 1.5;
                let pin_limit = 2. * n * pitch * MM * 550. / 1.5;
                let inertia = 7.85e-6
                    * PI
                    * w
                    * 1e-6
                    * 0.5
                    * (radius.powi(4) + n * planet_r.powi(4) * (s / p).powi(2));
                Self {
                    family,
                    ratio,
                    direction: 1.,
                    outer,
                    width: w,
                    pitch,
                    output_pitch: pitch,
                    ring_teeth,
                    count: d.planets,
                    eff: 0.954 - 0.002 * n,
                    drag: 0.045 + 0.006 * n,
                    mass,
                    inertia,
                    capacity,
                    pin_limit,
                }
            }
            Family::Cycloidal => {
                let ratio = d.lobes as f64;
                let pitch = d.pin_circle / 2.;
                let output_pitch = (16. + pitch - 4. - d.eccentric) / 2.;
                let width = d.disc;
                let outer = d.pin_circle + 13.;
                let r = pitch - 2. - d.relief;
                let area = PI * (r.powi(2) - 256. - 6. * (4. + d.eccentric + d.relief).powi(2));
                let mass = area.max(1.) * width * 7.85e-6 + 0.056 + 0.0016 * (ratio + 1.);
                let inertia =
                    mass * 1e-6 * (r * r / (2. * ratio * ratio) + d.eccentric.powi(2)) + 0.000002;
                let pin_limit = 1800. * d.eccentric * MM * ratio;
                let capacity = (width * 4. * 40. * pitch * MM * (ratio / 4.).max(1.) / 2.)
                    .min(3. * output_pitch * MM * 500.);
                Self {
                    family,
                    ratio,
                    direction: -1.,
                    outer,
                    width,
                    pitch,
                    output_pitch,
                    ring_teeth: d.lobes + 1,
                    count: 6,
                    eff: 0.88 - 0.003 * ratio,
                    drag: 0.14 + 0.008 * ratio,
                    mass,
                    inertia,
                    capacity,
                    pin_limit,
                }
            }
        }
    }
    pub fn output(&self, input: f64) -> f64 {
        self.direction * input / self.ratio
    }
    /// Exact rigid kinematics. Angular phase puts a gap on the first sun centerline.
    pub fn pose(&self, d: &Design, input: f64, i: u32) -> Pose {
        let out = self.output(input);
        match self.family {
            Family::Planetary => {
                let base = TAU * i as f64 / d.planets as f64;
                let a = base + out;
                let angle = out - (input - out - base) * d.sun as f64 / d.planet as f64
                    + base
                    + PI
                    + PI / d.planet as f64;
                Pose {
                    x: self.pitch * a.cos(),
                    y: self.pitch * a.sin(),
                    angle,
                }
            }
            Family::Cycloidal => Pose {
                x: d.eccentric * input.cos(),
                y: d.eccentric * input.sin(),
                angle: out,
            },
        }
    }
    pub fn stresses(&self, d: &Design, torque: f64) -> (f64, f64) {
        let pin = if self.family == Family::Planetary {
            torque / (d.planets as f64 * self.pitch * MM)
        } else {
            torque / (d.eccentric * MM * self.ratio)
        };
        (pin, torque / self.capacity.min(self.pin_limit))
    }
    pub fn check(&self, d: &Design) -> Vec<String> {
        let mut issues = Vec::new();
        match self.family {
            Family::Planetary => {
                if !(self.ring_teeth + d.sun).is_multiple_of(d.planets) {
                    issues.push("Planet spacing fails tooth phasing".into())
                }
                let gap = 2. * self.pitch * (PI / d.planets as f64).sin()
                    - d.module_mm * (d.planet as f64 + 2.);
                if gap < 0.2 {
                    issues.push(format!("Planet tips need {:.2} mm more spacing", 0.2 - gap))
                }
                if d.module_mm * (d.planet as f64 - 2.5) < 25. {
                    issues.push("Planet root too small for 608 bearing and rim".into())
                }
                if d.module_mm * (d.sun as f64 - 2.5) < 11. || d.sun < 17 || d.planet < 17 {
                    issues.push("Sun or planet root too thin for standard involute".into())
                }
                if d.face < 7. || d.face > 11. {
                    issues.push("Gear face needs 7–11 mm for the bearing and 12 mm pin".into())
                }
                if d.backlash > d.module_mm * 0.4 {
                    issues.push("Backlash removes too much tooth thickness".into())
                }
            }
            Family::Cycloidal => {
                let nn = self.ring_teeth as f64;
                if d.eccentric * nn >= self.pitch * 0.85 {
                    issues.push("Eccentricity folds the roller envelope".into())
                }
                let min_r = (0..=128)
                    .map(|i| {
                        let t = i as f64 * PI / 128.;
                        let k = d.eccentric * nn / self.pitch;
                        let dot = 1. + k * k * nn - k * (nn + 1.) * t.cos();
                        if dot > 0. {
                            self.pitch * (1. + k * k - 2. * k * t.cos()).max(0.).powf(1.5) / dot
                        } else {
                            1e6
                        }
                    })
                    .fold(1e6, f64::min);
                if min_r <= 2. + d.relief {
                    issues.push("Pin offset creates an undercut in disc".into())
                }
                let h = 4. + d.eccentric + d.relief;
                if self.output_pitch - h < 17.5
                    || self.output_pitch + h + 1.5 > self.pitch - d.eccentric - 2. - d.relief
                    || self.output_pitch < 2. * h + 1.5
                {
                    issues.push("Disc has insufficient web around output holes".into())
                }
                if d.disc < 9. || d.disc > 11. {
                    issues.push("Disc needs 9–11 mm for eccentric bearing and pins".into())
                }
                if d.eccentric > 2.5 {
                    issues.push("Eccentric leaves too little shaft wall".into())
                }
            }
        }
        issues
    }
}

/// External outline or internal ring opening in millimeters. Tooth center lies along +X.
/// A radial continuation connects the involute to the base of a short dedendum.
pub fn involute(z: u32, m: f64, backlash: f64, internal: bool) -> Vec<[f64; 2]> {
    let a = 20f64.to_radians();
    let p = z as f64 * m / 2.;
    let rb = p * a.cos();
    let sign = if internal { -1. } else { 1. };
    let root = p - sign * 1.25 * m;
    let tip = p + sign * m;
    let inv = |r: f64| {
        let alpha = (rb / r).min(1.).acos();
        alpha.tan() - alpha
    };
    let step = TAU / z as f64;
    let flank = |r: f64| {
        (step / 4. - backlash / (4. * p) + sign * (inv(p) - inv(r)))
            .clamp(step * 0.012, step * 0.49)
    };
    let mut v = Vec::new();
    for i in 0..z {
        let base = step * i as f64;
        let mut push = |r: f64, t: f64| v.push([r * (base + t).cos(), r * (base + t).sin()]);
        push(root, -step / 2.);
        for k in 0..=6 {
            let r = root + (tip - root) * k as f64 / 6.;
            push(r, -flank(r))
        }
        push(tip, 0.);
        for k in (0..=6).rev() {
            let r = root + (tip - root) * k as f64 / 6.;
            push(r, flank(r))
        }
    }
    v
}
/// Envelope of fixed rollers in the rotating disc frame, with one pin more than lobes.
pub fn cycloid(d: &Design, res: usize) -> Vec<[f64; 2]> {
    let n = d.lobes as f64 + 1.;
    let e = d.eccentric;
    let r = d.pin_circle / 2.;
    (0..res)
        .map(|i| {
            let t = TAU * i as f64 / res as f64;
            let (x, y) = (r * t.cos(), r * t.sin());
            let (u, v) = (e * (n * t).cos(), e * (n * t).sin());
            let (dx, dy) = (x - n * u, y - n * v);
            let a = (2. + d.relief) / dx.hypot(dy).max(1e-9);
            [x - u - a * dx, y - v - a * dy]
        })
        .collect()
}
