use super::*;
use std::f64::consts::{PI, SQRT_2, TAU};

/// Coils are numbered around the stator as seen from the output side.
/// Each signed phase index ±1..3 describes a tooth coil and its winding sense.
#[derive(Debug, Clone)]
pub struct Motor {
    pub routes_fit: bool,
    pub phase: Vec<i8>,
    pub winding_factor: f64,
    pub tooth: f64,
    pub root: f64,
    pub yoke: f64,
    pub rotor_od: f64,
    pub slot_area: f64,
    pub fill: f64,
    pub lead: f64,
    pub wire_len: f64,
    pub copper: f64,
    pub stator: f64,
    pub rotor: f64,
    pub magnets: f64,
    pub j: f64,
    pub resistance: f64,
    pub inductance: f64,
    pub kt: f64,
    pub flux: f64,
    pub tooth_b: f64,
    pub clearance: f64,
    pub core_coefficient: f64,
}
pub fn winding(slots: u32, poles: u32) -> (Vec<i8>, f64) {
    let mut phase = Vec::new();
    let mut sums = [(0., 0., 0); 3];
    for i in 0..slots {
        let angle = PI * (poles * i) as f64 / slots as f64;
        // Integer half-up rounding keeps opposite coils on the same phase axis.
        let sector = ((6 * poles * i + slots) / (2 * slots)) as usize % 6;
        let n = [1, -3, 2, -1, 3, -2][sector] as i8;
        let s = &mut sums[n.unsigned_abs() as usize - 1];
        let sign = n.signum() as f64;
        s.0 += sign * angle.cos();
        s.1 += sign * angle.sin();
        s.2 += 1;
        phase.push(n);
    }
    let k = if sums.iter().all(|s| s.2 * 3 == slots) {
        sums.iter()
            .map(|s| s.0.hypot(s.1) / s.2 as f64)
            .fold(1., f64::min)
            * (PI * poles as f64 / (2. * slots as f64)).sin().abs()
    } else {
        0.
    };
    (phase, k)
}
/// Fill each layer from the tooth shoe inward, reserving enamel, liner,
/// the shoe radius and a gap to the winding on the neighboring tooth.
pub fn wire_routes(
    d: &Design,
    root: f64,
    tooth: f64,
    mut place: impl FnMut(f64, f64),
) -> (bool, f64) {
    let pitch = d.wire() + 0.065;
    let mut count = 0;
    let mut height = 0.;
    let angle = PI / d.slots as f64;
    for layer in 0..64 {
        let offset = (layer as f64 + 0.5) * pitch + 0.16;
        let w = tooth * 0.5 + offset;
        let xmax = ((d.radius - 1.45).powi(2) - w * w).max(0.).sqrt() - pitch * 0.5;
        let xmin =
            (root + 0.25 + pitch * 0.5).max((w * angle.cos() + pitch * 0.5 + 0.1) / angle.sin());
        if xmax < xmin {
            break;
        }
        let n = ((xmax - xmin) / pitch).floor() as u32 + 1;
        let used = n.min(d.turns * d.strands - count);
        for k in 0..used {
            place(xmax - k as f64 * pitch, w)
        }
        height = offset + pitch * 0.5;
        count += used;
        if count == d.turns * d.strands {
            return (true, height);
        }
    }
    (false, height)
}
impl Motor {
    pub fn new(d: &Design) -> Self {
        let (phase, winding_factor) = winding(d.slots, d.poles);
        let (s, p, r, l) = (d.slots as f64, d.poles as f64, d.radius, d.stack_mm());
        let pole_pitch = TAU * (r + d.gap) / p;
        let clearance = 2. * (r + d.gap) * (PI / p).tan() - 10.;
        let rotor_od = 2. * (((r + d.gap + 2.).hypot(5.)) + 2.25);
        let yoke = (pole_pitch * 0.26).clamp(3.2, 7.);
        let tooth = (TAU * (r - 1.) / s * 0.415).max(2.5);
        let root = (r * 0.54).max(11. + yoke);
        let slot_area =
            (PI * ((r - 1.25).powi(2) - root.powi(2)) / s - tooth * (r - 1.25 - root)).max(0.1);
        let turns = d.turns as f64;
        let strands = d.strands as f64;
        let area = PI * d.wire().powi(2) / 4.;
        let fill = 2. * area * strands * turns / slot_area;
        let bundle = (turns * strands * area / 0.59 / (r - root - 2.).max(2.)).max(d.wire());
        let (routes_fit, height) = wire_routes(d, root, tooth, |_, _| {});
        let lead = (bundle + 1.2).max(height + 0.5);
        let perimeter = (2. * l + 2. * tooth + PI * (bundle + 0.8)) * MM;
        let path = turns * perimeter * s / 3. + 0.09;
        let wire_len = 3. * path * strands;
        let copper = wire_len * area * 1e-6 * 8960.;
        let stator =
            (PI * (r * r - (root - yoke).powi(2)) - slot_area * s) * l * 1e-9 * 7650. * 0.95;
        let magnets = p * 10. * 2. * l * 1e-9 * 7550.;
        let ro = rotor_od * 0.5;
        let rotor = (PI * (ro.powi(2) - (ro - 2.25).powi(2)) * (l + 2. * lead)
            + PI * (ro.powi(2) - 16.) * 2.5)
            * 7.85e-6;
        let j = (0.78 * rotor * ro.powi(2) + magnets * (r + d.gap + 1.).powi(2)) * 1e-6;
        // Magnetic circuit with a slotting allowance and extra air gap at flat magnet edges.
        let effective_gap = 1.14 * (d.gap + 25. / (6. * r));
        let bg = 1.345 * 2. / (2. + 1.06 * effective_gap) * 0.83;
        let spread = 10_f64.min(pole_pitch);
        let flux = bg * spread * l * 1e-6;
        let tooth_b = flux * (p / s) / (tooth * l * 1e-6 * 0.95);
        let connection = if d.delta { 3f64.sqrt() } else { 1. };
        let linkage = flux.min(1.65 * tooth * l * 1e-6 * 0.95 * s / p) * turns * s / 3.
            * winding_factor
            / connection;
        let kt = 1.5 * SQRT_2 * (p / 2.) * linkage;
        let resistance = 1.724e-8 * path / (area * strands * 1e-6 * connection.powi(2));
        let inductance = 4e-7 * PI * (turns / connection).powi(2) * s / 3. * tooth * l * 1e-6
            / ((effective_gap + 1.9) * MM)
            + 8e-6;
        let core_coefficient = stator * (tooth_b.min(1.65) / 1.5).powi(2);
        Self {
            routes_fit,
            phase,
            winding_factor,
            tooth,
            root,
            yoke,
            rotor_od,
            slot_area,
            fill,
            lead,
            wire_len,
            copper,
            stator,
            rotor,
            magnets,
            j,
            resistance,
            inductance,
            kt,
            flux,
            tooth_b,
            clearance,
            core_coefficient,
        }
    }
    pub fn r(&self, t: f64) -> f64 {
        self.resistance * (1. + 0.00393 * (t - 20.)).max(0.1)
    }
    pub fn k(&self, t: f64) -> f64 {
        self.kt * (1. - 0.0011 * (t - 20.)).clamp(0.5, 1.06)
    }
    pub fn core_loss(&self, d: &Design, omega: f64) -> f64 {
        let f = omega.abs() / TAU * d.poles as f64 * 0.5 / 50.;
        self.core_coefficient * (1.3 * f + 0.38 * f * f)
    }
    pub fn mass(&self) -> f64 {
        self.copper + self.stator + self.rotor + self.magnets
    }
}
