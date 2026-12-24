use super::*;
use std::sync::atomic::{AtomicBool, Ordering};

#[derive(Debug, Clone, Copy, Default)]
pub struct Temp {
    pub winding: f64,
    pub iron: f64,
    pub case: f64,
}
impl Temp {
    pub fn at(t: f64) -> Self {
        Self {
            winding: t,
            iron: t,
            case: t,
        }
    }
    pub fn diff(self, b: Self) -> f64 {
        (self.winding - b.winding)
            .abs()
            .max((self.iron - b.iron).abs())
            .max((self.case - b.case).abs())
    }
    pub fn energy(self, c: [f64; 3]) -> f64 {
        self.winding * c[0] + self.iron * c[1] + self.case * c[2]
    }
}
#[derive(Debug, Clone, Copy, Default)]
pub struct Point {
    pub torque: f64,
    pub rpm: f64,
    pub current: f64,
    pub loss: [f64; 3],
    pub watts: f64,
    pub output: f64,
    pub limit: &'static str,
    pub temperature: Temp,
}
impl Point {
    pub fn efficiency(&self) -> Option<f64> {
        if self.output > 0. && self.watts > 0. {
            Some(self.output / self.watts)
        } else {
            None
        }
    }
    pub fn loss(&self) -> f64 {
        self.loss.iter().sum()
    }
}
#[derive(Debug, Clone)]
pub struct Evaluation {
    pub continuous: Point,
    pub peak: Point,
    pub capacity: f64,
    pub density: f64,
    pub efficiency: f64,
    pub failures: Vec<String>,
    pub miss: f64,
    pub settled: bool,
}
impl Evaluation {
    pub fn passes(&self) -> bool {
        self.failures.is_empty()
    }
    pub fn reasons(&self) -> String {
        self.failures.join(" · ")
    }
}
#[derive(Debug, Clone, Copy, Default, PartialEq)]
pub enum Segment {
    #[default]
    Sustained,
    Burst,
    Motion,
}
impl Segment {
    pub fn label(self) -> &'static str {
        match self {
            Self::Sustained => "Continuous",
            Self::Burst => "Peak pulse",
            Self::Motion => "Load step",
        }
    }
}
#[derive(Debug, Clone, Copy, Default)]
pub struct Sample {
    pub segment: Segment,
    pub t: f64,
    pub p: Point,
    pub requested: f64,
    pub target_rpm: f64,
    pub angle: f64,
}
#[derive(Debug, Clone)]
pub struct Run {
    pub evaluation: Evaluation,
    pub trace: Vec<Sample>,
    pub first_limit: Option<Sample>,
    pub residual: f64,
    pub dt: f64,
    pub equilibrium_seconds: f64,
    pub motion_energy_error: f64,
    pub energy: Energy,
}

/// Two-second ramp energy in joules, with board dissipation even for
/// externally mounted controllers. Uses input and losses from the electrical
/// model and output work from the mechanical integration independently.
#[derive(Clone, Copy, Debug, Default)]
pub struct Energy {
    pub input: f64,
    pub load: f64,
    pub heat: f64,
    pub kinetic: f64,
}
impl Energy {
    pub fn residual(self) -> f64 {
        self.input - self.load - self.heat - self.kinetic
    }
}

/// Positive root of a*x² + b*x <= c, in the motoring quadrant.
fn ceiling(a: f64, b: f64, c: f64) -> f64 {
    if c <= 0. {
        0.
    } else {
        2. * c / (b + (b * b + 4. * a * c).sqrt()).max(1e-20)
    }
}
pub struct Model<'a> {
    pub a: &'a Assembly,
    pub d: &'a Design,
    pub c: &'a Conditions,
}
fn phase_voltage(c: &Conditions) -> f64 {
    c.volts / 6f64.sqrt() * 0.95
}

/// Upper bound before motor and gearbox losses. In point(), emf <= phase voltage
/// and electromagnetic power is 3 * emf * line current in RMS equivalents.
pub fn drive_ceiling(p: &Project) -> Option<f64> {
    let c = &p.conditions;
    [p.design.driver, Driver::N1, Driver::R4]
        .into_iter()
        .filter(|&driver| {
            driver == p.design.driver || (!p.locks.board && p.design.driver != Driver::Custom)
        })
        .map(|driver| Design { driver, ..p.design }.board())
        .filter(|b| (b.vmin..=b.vmax).contains(&c.volts))
        .map(|b| {
            (3. * phase_voltage(c) * c.current.min(b.rms)).min(c.watts.min(b.power) * (1. - b.loss))
        })
        .max_by(f64::total_cmp)
}

impl<'a> Model<'a> {
    pub fn new(a: &'a Assembly, d: &'a Design, c: &'a Conditions) -> Self {
        Self { a, d, c }
    }
    /// Positive-speed motoring. The supply can limit current independently of the phase voltage.
    pub fn point(&self, load: f64, rpm: f64, t: Temp, pulse: bool) -> Point {
        let (a, c, d) = (self.a, self.c, self.d);
        let b = a.board;
        let m = &a.motor;
        let g = &a.gear;
        let w = rpm * RPM;
        let wm = w * g.ratio;
        let r = m.r(t.winding);
        let k = m.k(t.case).max(1e-8);
        let iron = m.core_loss(d, wm);
        let drag = if w > 0. { g.drag } else { 0. };
        let iron_t = if wm > 1e-8 { iron / wm } else { 0. };
        let request = ((load + drag) / (g.ratio * g.eff) + iron_t) / k;
        let mut current = request;
        let mut limit = "";
        let mut cap = |allowed: f64, name: &'static str| {
            if current > allowed + 1e-9 {
                current = allowed.max(0.);
                limit = name
            }
        };
        let mechanical = g.capacity.min(g.pin_limit);
        if !pulse && d.stock(c) {
            cap((0.33 + iron_t) / k, "Stock sun endurance")
        }
        cap(
            ((mechanical + drag) / (g.ratio * g.eff) + iron_t) / k,
            "Reducer load",
        );
        let board_limit = if pulse && c.seconds <= b.pulse_time {
            b.pulse
        } else {
            b.rms
        };
        cap(board_limit, "Driver current");
        cap(c.current, "Phase current");
        let emf = k * wm / 3.;
        let xl = m.inductance * wm * d.poles as f64 / 2.;
        let v = phase_voltage(c);
        cap(
            ceiling(r * r + xl * xl, 2. * emf * r, v * v - emf * emf),
            "Bus voltage",
        );
        let avail = c.watts.min(b.power) * (1. - b.loss);
        cap(ceiling(3. * r, k * wm, avail), "Supply power");
        let over = t.winding >= c.winding_limit || t.case >= 80. || t.iron >= 155.;
        if over {
            limit = if t.case >= 80. {
                "Magnet temperature"
            } else if t.iron >= 155. {
                "Stator temperature"
            } else {
                "Winding temperature"
            };
            current = 0.
        }
        let torque = ((current * k - iron_t) * g.ratio * g.eff - drag).max(0.);
        let output = torque * w;
        let copper = 3. * current * current * r;
        let shaft = current * k * wm;
        let watts = (copper + shaft) / (1. - b.loss);
        let gear_heat = (shaft - iron - output).max(0.);
        let board_loss = watts - (shaft + copper);
        let loss = [
            copper,
            iron.min(shaft),
            gear_heat + if d.external { 0. } else { board_loss },
        ];
        Point {
            torque,
            rpm,
            current,
            loss,
            watts,
            output,
            limit,
            temperature: t,
        }
    }
    fn target(&self, p: Point) -> Temp {
        let [rw, ri, rc] = self.a.thermal;
        let case = self.c.ambient + p.loss() * rc;
        let iron = case + (p.loss[0] + p.loss[1]) * ri;
        Temp {
            case,
            iron,
            winding: iron + p.loss[0] * rw,
        }
    }
    fn advance(&self, p: Point, dt: f64) -> Temp {
        let [rw, ri, rc] = self.a.thermal;
        let [cw, ci, cc] = self.a.caps;
        let Temp {
            winding,
            iron,
            case,
        } = p.temperature;
        let wi = (winding - iron) / rw;
        let ic = (iron - case) / ri;
        let ca = (case - self.c.ambient) / rc;
        Temp {
            winding: winding + (p.loss[0] - wi) * dt / cw,
            iron: iron + (p.loss[1] + wi - ic) * dt / ci,
            case: case + (p.loss[2] + ic - ca) * dt / cc,
        }
    }
    pub fn equilibrium(&self, torque: f64, speed: f64) -> (Point, bool) {
        let mut p = self.point(torque, speed, Temp::at(self.c.ambient), false);
        for _ in 0..45 {
            if !p.limit.is_empty() {
                return (p, false);
            }
            let t = self.target(p);
            let diff = t.diff(p.temperature);
            p = self.point(torque, speed, t, false);
            if diff < 0.001 && p.limit.is_empty() {
                return (p, true);
            }
        }
        if p.limit.is_empty() {
            p.limit = "Thermal convergence"
        }
        (p, false)
    }
    pub fn continuous_limit(&self, speed: f64) -> f64 {
        let mut lo = 0.;
        let mut hi = self.a.gear.capacity.min(self.a.gear.pin_limit);
        for _ in 0..16 {
            let mid = (lo + hi) * 0.5;
            if self.equilibrium(mid, speed).1 {
                lo = mid
            } else {
                hi = mid
            }
        }
        lo
    }
    pub fn warm_start(&self, t: Temp) -> Temp {
        if self.c.warm {
            t
        } else {
            Temp::at(self.c.initial)
        }
    }
    pub fn evaluate(&self, s: Spec, capacity: bool) -> Evaluation {
        let (a, c) = (self.a, self.c);
        let mut failures = a.issues.clone();
        let mut miss = failures.len() as f64;
        for (key, x, max) in [
            ("Diameter", a.diameter, s.diameter),
            ("Thickness", a.depth, s.thickness),
        ] {
            if x > max + 1e-8 {
                failures.push(format!("{key} +{:.2} mm", x - max));
                miss += (x - max) / max
            }
        }
        let (continuous, settled) = self.equilibrium(s.continuous, s.speed);
        let detailed = capacity;
        let capacity = if detailed {
            self.continuous_limit(s.speed)
        } else {
            0.
        };
        if !settled {
            let short = if detailed {
                (s.continuous - capacity).max(0.)
            } else {
                (s.continuous - continuous.torque).max(0.)
            };
            failures.push(format!(
                "Continuous · {} ({:.2} N·m short at {:.0} rpm)",
                continuous.limit, short, s.speed
            ));
            miss += (1. - continuous.torque / s.continuous).max(0.01)
        }
        let mut peak = self.point(
            s.peak,
            c.peak_rpm,
            self.warm_start(continuous.temperature),
            true,
        );
        let max_dt = 0.1_f64.min(self.a.caps[0] * self.a.thermal[0] * 0.25);
        let steps = (c.seconds / max_dt).ceil() as u32;
        for _ in 0..steps {
            if !peak.limit.is_empty() {
                break;
            }
            peak = self.point(
                s.peak,
                c.peak_rpm,
                self.advance(peak, c.seconds / steps as f64),
                true,
            );
        }
        if !settled && c.warm {
            failures.push("Warm peak unproven".into())
        } else if !peak.limit.is_empty() {
            failures.push(format!(
                "Peak · {} ({:.2} N·m short)",
                peak.limit,
                (s.peak - peak.torque).max(0.)
            ));
            miss += (1. - peak.torque / s.peak).max(0.01)
        }
        Evaluation {
            failures,
            miss,
            capacity,
            density: capacity / a.mass,
            continuous,
            peak,
            efficiency: continuous.efficiency().unwrap_or(0.),
            settled,
        }
    }
    /// Integrate warming, pulse, then a distinct dynamometer ramp and output-load step.
    /// Thermal integration uses a bounded step. Angular momentum uses a separate 1 ms clock.
    pub fn run(&self, s: Spec, step: f64, cancel: &AtomicBool) -> Option<Run> {
        let mut evaluation = self.evaluate(s, true);
        for c in self.a.gear.cycle(self.d) {
            if let Some(reason) = c.conflict() {
                evaluation.failures.push(reason);
                evaluation.miss += 1.
            }
        }
        let mut trace = Vec::with_capacity(2500);
        let mut first_limit = None;
        let mut residual = 0f64;
        let dt = step
            .clamp(0.002, 0.25)
            .min(self.a.caps[0] * self.a.thermal[0] * 0.25);
        let mut record = |x: Sample| {
            if first_limit.is_none() && !x.p.limit.is_empty() {
                first_limit = Some(x)
            }
            trace.push(x)
        };
        let mut temp = Temp::at(self.c.ambient);
        let mut elapsed = 0.;
        let mut next = 0.;
        let mut stable;
        let mut stored = 0.;
        let start = temp.energy(self.a.caps);
        loop {
            if cancel.load(Ordering::Relaxed) {
                return None;
            }
            let mut p = self.point(s.continuous, s.speed, temp, false);
            stable = p.limit.is_empty() && self.target(p).diff(temp) < 0.015;
            if elapsed >= 18000. && !stable && p.limit.is_empty() {
                p.limit = "Thermal convergence"
            }
            if elapsed >= next || !p.limit.is_empty() || stable {
                record(Sample {
                    segment: Segment::Sustained,
                    t: elapsed,
                    p,
                    requested: s.continuous,
                    target_rpm: s.speed,
                    angle: elapsed * s.speed * RPM * self.a.gear.ratio,
                });
                next = elapsed + 0.1 + elapsed * 0.012;
            }
            if !p.limit.is_empty() || stable {
                if !stable && evaluation.settled {
                    evaluation
                        .failures
                        .push(format!("Sustained trace · {}", p.limit));
                    evaluation.settled = false;
                    evaluation.continuous = p;
                }
                break;
            }
            stored += dt * (p.loss() - (temp.case - self.c.ambient) / self.a.thermal[2]);
            temp = self.advance(p, dt);
            elapsed += dt;
        }
        residual = residual.max((temp.energy(self.a.caps) - start - stored).abs());
        let equilibrium_seconds = elapsed;
        if !self.c.warm || stable {
            let duration = self.c.seconds;
            let n = (duration / (dt * 0.05).min(0.005)).ceil().max(2.) as usize;
            let h = duration / n as f64;
            temp = self.warm_start(if evaluation.settled {
                evaluation.continuous.temperature
            } else {
                temp
            });
            for i in 0..=n {
                if cancel.load(Ordering::Relaxed) {
                    return None;
                }
                let p = self.point(s.peak, self.c.peak_rpm, temp, true);
                let t = i as f64 * h;
                record(Sample {
                    segment: Segment::Burst,
                    t,
                    p,
                    requested: s.peak,
                    target_rpm: self.c.peak_rpm,
                    angle: t * self.c.peak_rpm * RPM * self.a.gear.ratio,
                });
                if !p.limit.is_empty() {
                    if evaluation.peak.limit.is_empty() {
                        evaluation
                            .failures
                            .push(format!("Pulse trace · {}", p.limit))
                    }
                    evaluation.peak = p;
                    break;
                }
                if i == n {
                    evaluation.peak = p;
                    break;
                }
                temp = self.advance(p, h);
            }
        }
        let target = s.speed * RPM;
        let mut omega = 0f64;
        let mut theta = 0.;
        let inertia = self.a.inertia;
        let n = (2. / (dt * 0.01).clamp(0.0001, 0.001)).ceil() as usize;
        let h = 2. / n as f64;
        let mut work = 0.;
        let mut energy = Energy::default();
        temp = Temp::at(self.c.ambient);
        for i in 0..=n {
            if cancel.load(Ordering::Relaxed) {
                return None;
            }
            let t = i as f64 * h;
            let load = if t < 0.8 {
                s.continuous * 0.15
            } else {
                s.continuous
            };
            let required = (load + (target - omega) * inertia / 0.04).clamp(0., s.peak);
            let p = self.point(
                required,
                omega / RPM,
                temp,
                t < self.c.seconds.min(self.a.board.pulse_time),
            );
            if i % (n / 1000) == 0 || i == n {
                record(Sample {
                    segment: Segment::Motion,
                    t,
                    p,
                    requested: required,
                    target_rpm: s.speed,
                    angle: theta * self.a.gear.ratio,
                });
            }
            if i == n {
                break;
            }
            let w2 = (omega + (p.torque - load) * h / inertia).max(0.);
            // End the step at zero speed if the load stalls the shaft.
            let moving = if w2 == 0. && p.torque < load {
                (omega * inertia / (load - p.torque)).min(h)
            } else {
                h
            };
            let dtheta = 0.5 * (w2 + omega) * moving;
            energy.input += p.watts * h;
            energy.load += load * dtheta;
            let external = if self.d.external {
                p.watts * self.a.board.loss
            } else {
                0.
            };
            energy.heat += (p.loss() + external) * h;
            work += (p.torque - load) * dtheta;
            theta += dtheta;
            omega = w2;
            temp = self.advance(p, h);
        }
        energy.kinetic = 0.5 * inertia * omega * omega;
        Some(Run {
            energy,
            trace,
            evaluation,
            first_limit,
            residual,
            dt,
            equilibrium_seconds,
            motion_energy_error: (work - 0.5 * inertia * omega * omega).abs(),
        })
    }
}
