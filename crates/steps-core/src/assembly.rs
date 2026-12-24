use super::*;
use std::f64::consts::PI;

#[derive(Debug, Clone, Copy, PartialEq, Eq, Default, Hash)]
pub enum Group {
    #[default]
    Housing,
    Board,
    Rotor,
    Stator,
    Winding,
    Magnet,
    Shaft,
    Bearing,
    Input,
    Stage,
    Ring,
    Carrier,
    Fixing,
}
impl Group {
    pub const ALL: [Self; 13] = [
        Self::Housing,
        Self::Board,
        Self::Rotor,
        Self::Stator,
        Self::Winding,
        Self::Magnet,
        Self::Shaft,
        Self::Bearing,
        Self::Input,
        Self::Stage,
        Self::Ring,
        Self::Carrier,
        Self::Fixing,
    ];
    pub fn name(self, f: Family) -> &'static str {
        use Group::*;
        match self {
            Housing => "Housing",
            Board => "Drive & encoder",
            Rotor => "Rotor bell",
            Stator => "Stator core",
            Winding => "Windings",
            Magnet => "Magnets",
            Shaft => "Input shaft",
            Bearing => "Bearings",
            Input => {
                if f == Family::Planetary {
                    "Sun gear"
                } else {
                    "Eccentric"
                }
            }
            Stage => {
                if f == Family::Planetary {
                    "Planets"
                } else {
                    "Cycloidal disc"
                }
            }
            Ring => {
                if f == Family::Planetary {
                    "Ring gear"
                } else {
                    "Pin ring"
                }
            }
            Carrier => "Output carrier",
            Fixing => "Fasteners",
        }
    }
}
#[derive(Clone, Debug)]
pub struct Line {
    pub group: Group,
    pub id: &'static str,
    pub label: String,
    pub qty: f64,
    pub unit: Option<f64>,
    pub basis: &'static str,
    pub note: String,
}
#[derive(Clone, Default, Debug)]
pub struct Cost {
    pub lines: Vec<Line>,
    pub low: f64,
    pub high: f64,
    pub unknown: usize,
}
impl Cost {
    pub fn total(&self) -> f64 {
        (self.low + self.high) / 2.
    }
    pub fn push(&mut self, l: Line) {
        if let Some(price) = l.unit {
            let v = price * l.qty;
            let spread = match l.basis {
                "Listed" | "Entered" => 0.,
                "Allow." => 0.25,
                _ => 0.35,
            };
            self.low += v * (1. - spread);
            self.high += v * (1. + spread)
        } else {
            self.unknown += 1
        }
        self.lines.push(l);
    }
}
#[derive(Clone, Debug)]
pub struct Assembly {
    pub motor: Motor,
    pub gear: Reducer,
    pub board: Board,
    pub inner: f64,
    pub diameter: f64,
    pub depth: f64,
    pub mass: f64,
    pub case_mass: f64,
    pub back: f64,
    pub stack_z: f64,
    pub gear_z: f64,
    pub carrier_z: f64,
    pub cover_z: f64,
    pub thermal: [f64; 3],
    pub caps: [f64; 3],
    pub inertia: f64,
    pub area: f64,
    pub issues: Vec<String>,
    pub warnings: Vec<(Group, String)>,
}
impl Assembly {
    pub fn new(d: &Design, c: &Conditions) -> Self {
        let m = Motor::new(d);
        let g = d.reducer();
        let board = d.board();
        let mut issues = g.check(d);
        let mut warnings = Vec::new();
        let inner = g.outer.max(m.rotor_od + 2.4);
        // The end lands add 3 mm of radial stock beyond the cylindrical wall.
        let diameter = inner + 2. * (d.wall + 3.);
        let back = if d.external {
            6.5
        } else {
            board.height.max(5.) + 8. + 3.
        };
        let stack_z = back + 4. + m.lead;
        let gear_z = stack_z + d.stack_mm() + m.lead + 5.;
        let carrier_z = gear_z + g.width + 0.5;
        let cover_z = carrier_z
            + if d.family == Family::Cycloidal {
                6.5
            } else {
                4.5
            };
        let depth = cover_z + 11.;
        let case_mass = 2.7e-6
            * PI
            * ((diameter.powi(2) - inner.powi(2)) * 0.25 * (cover_z - back + 3.)
                - (diameter.powi(2) - (diameter - 6.).powi(2)) * 0.25 * (gear_z - back - 6.)
                + inner.powi(2) * 0.25 * 4.
                + (inner.powi(2) - (d.bore() + 12.).powi(2)) * 1.75
                + (m.root - m.yoke).powi(2) * d.stack_mm() * 0.5);
        let carrier_mass =
            2.7e-6 * PI * ((g.output_pitch + 5.).powi(2) * 4. + d.bore().powi(2) * 2.5);
        let mass = m.mass()
            + g.mass
            + case_mass
            + carrier_mass
            + 0.050
            + if d.large_bearing { 0.026 } else { 0.021 }
            + if d.external { 0. } else { board.mass + 0.009 };
        let inertia = (m.j + g.inertia + 0.000001) * g.ratio * g.ratio
            + carrier_mass * (g.output_pitch * MM).powi(2) * 0.6
            + c.load_inertia;
        let area = PI * diameter * (depth + diameter * 0.5) * 1e-6;
        let thermal = [
            0.48 * 20. / d.stack_mm(),
            0.68 * 40. / d.radius,
            1. / (c.cooling * area + c.mount),
        ];
        let caps = [
            m.copper * 385.,
            m.stator * 475.,
            case_mass * 900. + (m.rotor + m.magnets) * 460.,
        ];
        if m.winding_factor < 0.7 || !d.poles.is_multiple_of(2) {
            issues.push("Choose a balanced three-phase winding with even pole count".into())
        }
        if m.clearance < 0.1 {
            issues.push(format!(
                "Rotor magnets need {:.2} mm more pitch",
                0.1 - m.clearance
            ))
        }
        if !m.routes_fit {
            issues.push(
                "Coil will not fit between adjacent teeth. Reduce turns, strands or wire diameter."
                    .into(),
            )
        }
        if m.fill > 0.56 {
            issues.push(format!(
                "Copper fill {:.1}% exceeds 56% slot allowance",
                100. * m.fill
            ))
        }
        if m.lead > d.radius - m.root - 1.0 {
            issues.push("End turns extend past tooth".into())
        }
        if board.width.hypot(board.length + 2. * board.connector) > inner - 1. && !d.external {
            issues.push("Board or connector exceeds housing ID".into())
        }
        if board.pattern[0] < 6.5
            || board.pattern[1] < 6.5
            || board.pattern[0].hypot(board.pattern[1]) < 15.
        {
            issues.push("Board mounting holes conflict with the central encoder or spacers".into())
        }
        if board.height < 3. {
            issues.push("Allow at least 3 mm for the PCB and encoder".into())
        }
        if board.pattern[0] + 5.5 > board.width || board.pattern[1] + 5.5 > board.length {
            issues.push("Board holes violate the edge keepout".into())
        }
        if c.volts < board.vmin || c.volts > board.vmax {
            issues.push(format!(
                "Supply outside {:.0}–{:.0} V board range",
                board.vmin, board.vmax
            ))
        }
        if board.pulse < board.rms {
            issues.push("Board burst current below continuous rating".into())
        }
        if c.radial_load + 1.6 * c.axial_load > if d.large_bearing { 1800. } else { 1200. } {
            issues.push("Output bearing static load screen exceeded".into())
        }
        if m.fill > 0.43 {
            warnings.push((
                Group::Winding,
                format!(
                    "Tight slot fill ({:.0}%). Check enamel, slot liner and winding access.",
                    100. * m.fill
                ),
            ))
        }
        if m.tooth_b > 1.65 {
            warnings.push((Group::Stator,format!("Tooth estimate {:.2} T. Flux capped at 1.65 T. Check the lamination B–H curve.",m.tooth_b)))
        }
        if d.gap < 3. * c.process_mm + 0.15 {
            warnings.push((
                Group::Rotor,
                format!(
                    "Air gap {:.2} mm. Check rotor runout and magnet adhesive thickness.",
                    d.gap
                ),
            ))
        }
        if c.process_mm > 0.012 {
            warnings.push((Group::Bearing,format!("Bearing seats need about ±0.012 mm. Shop setting ±{:.3} mm. Use a finish boring pass and verify the fit.",c.process_mm)))
        }
        if d.family == Family::Cycloidal {
            warnings.push((Group::Stage,"Single disc is unbalanced. Check eccentric loads, pin hardness and balance before fabrication.".into()));
            if d.relief < 2. * c.process_mm {
                warnings.push((Group::Stage,format!("{:.3} mm profile relief is below two process tolerances. Consider wire EDM or more relief.",d.relief)))
            }
        } else if d.backlash < 2. * c.process_mm {
            warnings.push((Group::Ring,format!("{:.3} mm backlash. Check tooth finish and shaft centers. Consider gear cutting.",d.backlash)))
        }
        if d.large_bearing {
            warnings.push((
                Group::Bearing,
                "Open bearing needs a seal and lubricant. Use a machined retaining lip.".into(),
            ))
        }
        if d.external {
            warnings.push((Group::Board,"External board excluded from size and mass. Retain encoder alignment and allow lead clearance.".into()))
        }
        if d.driver != Driver::Custom {
            warnings.push((Group::Board,"Confirm board hole pattern, connectors and pulse duration against vendor CAD and cooling data.".into()))
        }
        if d.stock(c) {
            warnings.push((Group::Input,"S45C stock sun screened at 0.33 N·m for surface durability. Verify duty, bore retention and peak loads.".into()))
        }
        if d.wall < 2. {
            warnings.push((
                Group::Housing,
                "Thin end lands at the M3 pattern. Increase wall to 2 mm or check thread breakout."
                    .into(),
            ))
        }
        Self {
            motor: m,
            gear: g,
            board,
            inner,
            diameter,
            depth,
            mass,
            case_mass,
            back,
            stack_z,
            gear_z,
            carrier_z,
            cover_z,
            thermal,
            caps,
            inertia,
            area,
            issues,
            warnings,
        }
    }
    pub fn volume_l(&self) -> f64 {
        PI * self.diameter.powi(2) * self.depth / 4e6
    }
    pub fn cost(&self, d: &Design, c: &Conditions, cat: &Catalog) -> Cost {
        use Group::*;
        let mut bill = Cost::default();
        let mut buy = |id: &'static str, group: Group, qty: f64| {
            let p = cat.part(id);
            bill.push(Line {
                id,
                group,
                label: p.name.clone(),
                qty,
                unit: p.price,
                basis: match p.basis.as_str() {
                    "listed" => "Listed",
                    "entered" => "Entered",
                    _ => "Allow.",
                },
                note: p.fit.clone(),
            });
        };
        if d.driver != Driver::Custom {
            buy(if d.driver == Driver::N1 { "n1" } else { "r4" }, Board, 1.)
        }
        buy("sense", Board, 1.);
        buy("688", Bearing, 2.);
        buy(if d.large_bearing { "6806" } else { "6805" }, Bearing, 1.);
        if !d.large_bearing {
            buy("clip", Bearing, 1.)
        }
        if d.stack >= 20 {
            buy("m20", Magnet, (d.stack / 20 * d.poles) as f64)
        }
        if !d.stack.is_multiple_of(20) {
            buy("m10", Magnet, d.poles as f64)
        }
        buy(
            match d.awg {
                20 => "w20",
                22 => "w22",
                _ => "w24",
            },
            Winding,
            self.motor.wire_len,
        );
        buy("m3", Fixing, if d.external { 12. } else { 16. });
        if !d.external {
            buy("spacer", Fixing, 4.)
        }
        buy("d8", Stage, self.gear.count as f64);
        if d.family == Family::Planetary {
            if d.stock(c) {
                buy("sun20", Input, 1.)
            }
            buy("608", Bearing, d.planets as f64);
        } else {
            buy("6002", Bearing, 1.);
            buy("d4", Ring, self.gear.ring_teeth as f64)
        }
        if d.driver == Driver::Custom {
            bill.push(Line {
                id: "",
                group: Board,
                label: "Custom board + encoder".into(),
                qty: 1.,
                unit: self.board.price,
                basis: "Entered",
                note: "User board, including position sensor".into(),
            })
        }
        let setup = 1. / c.quantity.max(1) as f64;
        let mut make = |group, label: &str, n: f64, price: f64, note: &str| {
            bill.push(Line {
                id: "",
                group,
                label: label.into(),
                qty: n,
                unit: Some(price * c.custom_factor),
                basis: "Make",
                note: note.into(),
            });
        };
        make(
            Housing,
            "Shell & covers",
            1.,
            16. + self.case_mass * 26. + 24. * setup,
            "Turn and finish bore · 6061",
        );
        make(
            Shaft,
            "Stepped shaft",
            1.,
            6. + 6. * setup,
            "Ground 8 mm journal · steel",
        );
        make(
            Carrier,
            "Output carrier",
            1.,
            10. + 14. * setup,
            "Mill and ream · 6061",
        );
        make(
            Stator,
            "Lamination stack",
            1.,
            8. + self.motor.stator * 38. + 25. * setup,
            "Insulated electrical steel · cut and stack",
        );
        make(
            Rotor,
            "Rotor bell",
            1.,
            9. + self.motor.rotor * 24. + 13. * setup,
            "Turn and pocket · low carbon steel",
        );
        if d.family == Family::Planetary {
            if !d.stock(c) {
                make(
                    Input,
                    "Custom sun",
                    1.,
                    10. + 8. * setup,
                    "Cut 20° teeth · steel, 8 mm bore",
                )
            }
            make(
                Stage,
                "Planet gears",
                d.planets as f64,
                6. + 9. * setup / d.planets as f64,
                "Gear cut · bore for 608",
            );
            make(
                Ring,
                "Internal gear",
                1.,
                16. + 20. * setup,
                "Shape or EDM · steel",
            );
        } else {
            make(
                Input,
                "Eccentric sleeve",
                1.,
                8. + 10. * setup,
                "Turn eccentric journal · steel",
            );
            make(
                Ring,
                "Pin support",
                1.,
                7. + 12. * setup,
                "Ream dowel pattern · aluminum",
            );
            make(
                Stage,
                "Cycloidal disc",
                1.,
                13. + d.lobes as f64 * 0.6 + 18. * setup,
                "Profile machining · prehardened steel",
            );
        }
        make(
            Winding,
            "Coil labor",
            1.,
            c.labor * (0.18 + d.turns as f64 * d.slots as f64 / 800.),
            "Winding and termination",
        );
        make(Fixing, "Assembly", 1., c.labor * 0.5, "Half-hour allowance");
        make(
            Fixing,
            "Consumables",
            1.,
            5.,
            "Insulation, grease, adhesive and leads",
        );
        bill
    }
}
