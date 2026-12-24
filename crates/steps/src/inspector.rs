use super::{bench::*, style::*};
use Keycap::*;
use bevy_egui::egui::*;
use steps_core::*;

fn comparisons(ui: &mut Ui, b: &mut Bench, r: SearchResult) {
    let d = b.p.design;
    let ok = r.choices.iter().any(|x| x.eval.passes());
    let s = b.p.spec;
    section(
        ui,
        if ok {
            "Best found   /   sampled designs"
        } else {
            "No match in explored range"
        },
    );
    hint(
        ui,
        format!(
            "{:.2} N·m at {:.0} rpm   ·   {:.2} N·m peak\nMaximum Ø{:.1} × {:.1} mm",
            s.continuous, s.speed, s.peak, s.diameter, s.thickness
        ),
    );
    if ok {
        let e = &b.eval;
        value(ui, "Sustained capacity", format!("{:.2} N·m", e.capacity));
        value(
            ui,
            "Peak delivered",
            if e.settled || !b.p.conditions.warm {
                format!("{:.2} N·m", e.peak.torque)
            } else {
                "Unproven".into()
            },
        );
        value(
            ui,
            "Volume density",
            format!("{:.2} N·m/L", e.capacity / b.a.volume_l()),
        );
        value(
            ui,
            "Unit cost",
            if b.cost.unknown > 0 {
                "Partial".into()
            } else {
                format!("USD {:.0} – {:.0}", b.cost.low, b.cost.high)
            },
        );
    } else {
        warn(
            ui,
            "Current design retained. Select a near miss to inspect it or adjust the targets and locks.",
        )
    }
    section(ui, &format!("{} trials   /   {} ms", r.checked, r.ms));
    let mut pick = None;
    for family in [Family::Planetary, Family::Cycloidal] {
        for (i, x) in r
            .choices
            .iter()
            .enumerate()
            .filter(|(_, x)| x.design.family == family)
        {
            let active = x.design == d;
            let s = format!(
                "{}    {:.2} N·m/kg    {:.1}%    {}",
                family.name(),
                x.eval.density,
                x.eval.efficiency * 100.,
                x.cost.map(|v| format!("$ {v:.0}")).unwrap_or("TBD".into())
            );
            let area = row(ui, 34.);
            if cap(
                ui,
                &format!("result{i}"),
                area,
                &s,
                if active { On } else { Normal },
            )
            .clicked()
            {
                pick = Some(i)
            }
            if !x.eval.passes() {
                warn(ui, x.eval.reasons())
            } else {
                hint(
                    ui,
                    format!(
                        "{}Ø{:.1} × {:.1} mm   ·   {:.2} kg   ·   {:.2} : 1",
                        if i == 0 { "Best  ·  " } else { "" },
                        x.diameter,
                        x.depth,
                        x.mass,
                        x.design.reducer().ratio
                    ),
                )
            }
        }
    }
    if let Some(i) = pick {
        b.select_candidate(i)
    }
    hint(
        ui,
        "Scores weight efficiency and sustained torque per kg equally. Lower known cost breaks close ties. Each family keeps its own alternatives.",
    );
    hint(
        ui,
        "Search samples 12–24 slots, 10–40 mm stacks, 4–22 turns, eight gear pairs or 5–10 lobes, then refines the leaders. Locked values override these ranges.",
    );
}
pub fn spec(ui: &mut Ui, b: &mut Bench) {
    if b.comparing
        && let Some(r) = b.results.clone()
    {
        comparisons(ui, b, r);
        return;
    }
    let s = &mut b.p.spec;
    section(ui, "Output requirements");
    field(ui, "Peak torque", &mut s.peak, -1e7..=1e7, 0.1, "N·m", 2);
    field(
        ui,
        "Continuous torque",
        &mut s.continuous,
        -1e7..=1e7,
        0.1,
        "N·m",
        2,
    );
    field(ui, "Loaded speed", &mut s.speed, -1e7..=1e7, 1., "rpm", 1);
    ui.add_space(3.);
    ui.separator();
    section(ui, "Maximum dimensions");
    field(
        ui,
        "Outer diameter",
        &mut s.diameter,
        -1e7..=1e7,
        0.5,
        "mm",
        1,
    );
    field(
        ui,
        "Total thickness",
        &mut s.thickness,
        -1e7..=1e7,
        0.5,
        "mm",
        1,
    );
    ui.add_space(4.);
    let c = b.p.conditions;
    hint(
        ui,
        format!(
            "{:.0} V   /   {:.0} °C   /   {:.2} s {} peak at {:.0} rpm",
            c.volts,
            c.ambient,
            c.seconds,
            if c.warm { "warm" } else { "preset" },
            c.peak_rpm
        ),
    );
    if let Some(err) = s.errors() {
        warn(ui, err)
    }
    if button(
        ui,
        if b.advanced {
            "−   Advanced settings"
        } else {
            "+   Advanced settings"
        },
        Normal,
    ) {
        b.advanced = !b.advanced
    }
    if b.advanced {
        advanced(ui, b)
    }
    if let Some(r) = &b.results {
        if r.choices.iter().all(|x| !x.eval.passes()) {
            warn(
                ui,
                "No match found. Compare results to inspect the closest designs.",
            )
        } else {
            hint(
                ui,
                format!("{} trials   ·   {} ms   ·   results ready", r.checked, r.ms),
            )
        }
    }
    if !b.eval.passes() {
        section(ui, "Outside target");
        for s in &b.eval.failures {
            warn(ui, s)
        }
    }
    ui.separator();
    section(ui, "Design locks");
    locks(ui, &mut b.p.locks);
}
fn locks(ui: &mut Ui, l: &mut Locks) {
    toggle(ui, &mut l.family, "Reducer family");
    toggle(ui, &mut l.reducer, "Gear geometry and family");
    toggle(ui, &mut l.motor, "Stator, rotor and magnets");
    toggle(ui, &mut l.winding, "Winding");
    toggle(ui, &mut l.bearing, "Output bearing");
    toggle(ui, &mut l.board, "Controller choice");
}
fn advanced(ui: &mut Ui, b: &mut Bench) {
    toggle(ui, &mut b.autorank, "Auto-search after spec edits");
    let c = &mut b.p.conditions;
    section(ui, "Electrical limits");
    field(ui, "DC bus", &mut c.volts, 6.0..=110., 0.5, "V", 1);
    field(
        ui,
        "Power available",
        &mut c.watts,
        1.0..=20000.,
        10.,
        "W",
        0,
    );
    field(
        ui,
        "Line current RMS",
        &mut c.current,
        0.1..=200.,
        0.5,
        "A",
        1,
    );
    section(ui, "Environment & load");
    field(ui, "Ambient", &mut c.ambient, -30.0..=100., 0.5, "°C", 1);
    field(
        ui,
        "Convection",
        &mut c.cooling,
        1.0..=100.,
        0.2,
        "W/m²K",
        1,
    );
    field(
        ui,
        "Mount conductance",
        &mut c.mount,
        0.0..=20.,
        0.05,
        "W/K",
        2,
    );
    field(
        ui,
        "Winding limit",
        &mut c.winding_limit,
        50.0..=220.,
        1.,
        "°C",
        0,
    );
    field(
        ui,
        "Load inertia",
        &mut c.load_inertia,
        0.0..=10.,
        0.001,
        "kg·m²",
        4,
    );
    field(
        ui,
        "Radial load",
        &mut c.radial_load,
        0.0..=100000.,
        1.,
        "N",
        0,
    );
    field(
        ui,
        "Axial load",
        &mut c.axial_load,
        0.0..=100000.,
        1.,
        "N",
        0,
    );
    section(ui, "Peak test");
    field(ui, "Duration", &mut c.seconds, 0.01..=60., 0.05, "s", 2);
    field(
        ui,
        "Peak speed",
        &mut c.peak_rpm,
        0.0..=10000.,
        1.,
        "rpm",
        0,
    );
    toggle(ui, &mut c.warm, "Start at steady temperature");
    if !c.warm {
        field(
            ui,
            "Start temperature",
            &mut c.initial,
            -30.0..=200.,
            0.5,
            "°C",
            1,
        );
    }
    section(ui, "Production");
    field(
        ui,
        "Tolerance ±",
        &mut c.process_mm,
        0.0001..=2.,
        0.001,
        "mm",
        4,
    );
    field(ui, "Quantity", &mut c.quantity, 1..=100000, 1., "pcs", 0);
    field(ui, "Labor rate", &mut c.labor, 0.0..=2000., 1., "$/h", 1);
    field(
        ui,
        "Custom cost factor",
        &mut c.custom_factor,
        0.01..=100.,
        0.01,
        "×",
        2,
    );
    toggle(ui, &mut c.omit_sun, "Treat stock sun as unavailable");
    hint(
        ui,
        "Default cooling assumes still air and no added heat sink. Positive mount conductance adds a path to ambient.",
    );
    ui.separator();
}
pub fn design(ui: &mut Ui, b: &mut Bench) {
    let d = &mut b.p.design;
    choose(
        ui,
        "family",
        &mut d.family,
        &[
            (Family::Planetary, "Planetary"),
            (Family::Cycloidal, "Cycloidal"),
        ],
    );
    let family = d.family;
    let sel = b.selected.unwrap_or(if family == Family::Planetary {
        Group::Stage
    } else {
        Group::Ring
    });
    let group = sel.name(family);
    let r = row(ui, 30.);
    left(ui, r.left(), r.center().y, group, bold(19.), INK);
    let iso = b.isolated == Some(sel);
    if cap(
        ui,
        "iso",
        rect(r.right() - 134., r.top(), 68., 28.),
        if iso { "Show all" } else { "Isolate" },
        if iso { On } else { Normal },
    )
    .clicked()
    {
        b.isolated = if iso { None } else { Some(sel) };
        b.hidden.clear();
    }
    let hide = b.hidden.contains(&sel);
    if cap(
        ui,
        "hide",
        rect(r.right() - 61., r.top(), 61., 28.),
        if hide { "Unhide" } else { "Hide" },
        Normal,
    )
    .clicked()
    {
        b.isolated = None;
        if hide {
            b.hidden.retain(|&x| x != sel)
        } else {
            b.hidden.push(sel)
        }
    }
    let g = &b.a.gear;
    let m = &b.a.motor;
    use Group::*;
    match sel {
        Stage | Ring | Input | Carrier => {
            if family == Family::Planetary {
                field(ui, "Sun teeth", &mut d.sun, 12..=48, 0.2, "z", 0);
                field(ui, "Planet teeth", &mut d.planet, 12..=80, 0.2, "z", 0);
                field(ui, "Planet count", &mut d.planets, 2..=6, 0.1, "pcs", 0);
                field(ui, "Module", &mut d.module_mm, 0.5..=2., 0.01, "mm", 2);
                field(ui, "Face width", &mut d.face, 5.0..=18., 0.1, "mm", 2);
                field(ui, "Backlash", &mut d.backlash, 0.0..=0.5, 0.005, "mm", 3);
                value(ui, "Fixed ring", format!("{} teeth", g.ring_teeth));
                value(
                    ui,
                    "Sun source",
                    if d.stock(&b.p.conditions) {
                        "KHK SSA1-20"
                    } else {
                        "Machine"
                    },
                );
                toggle(ui, &mut b.p.conditions.omit_sun, "Exclude purchased sun");
                hint(
                    ui,
                    "Stock option uses 20 teeth, module 1, 10 mm face and 0.08–0.18 mm backlash.",
                )
            } else {
                field(ui, "Disc lobes", &mut d.lobes, 4..=16, 0.1, "z", 0);
                field(
                    ui,
                    "Pin circle Ø",
                    &mut d.pin_circle,
                    55.0..=165.,
                    0.25,
                    "mm",
                    2,
                );
                field(
                    ui,
                    "Eccentricity",
                    &mut d.eccentric,
                    0.1..=4.,
                    0.01,
                    "mm",
                    2,
                );
                field(ui, "Disc thickness", &mut d.disc, 5.0..=15., 0.1, "mm", 2);
                field(
                    ui,
                    "Profile relief",
                    &mut d.relief,
                    0.0..=0.5,
                    0.002,
                    "mm",
                    3,
                );
                value(ui, "Fixed rollers", format!("{} × Ø4", g.ring_teeth));
                value(
                    ui,
                    "Output pin circle",
                    format!("Ø{:.1} mm", g.output_pitch * 2.),
                );
                hint(
                    ui,
                    "A fixed ring with one extra pin reverses the output direction.",
                )
            }
            value(ui, "Reduction", format!("{:.3} : 1", g.ratio));
            for clearance in b.cycle {
                value(
                    ui,
                    clearance.feature,
                    format!("{:.3} mm  @ {:.1}°", clearance.gap, clearance.input_deg),
                );
            }
            hint(
                ui,
                "Smallest sampled clearance and input angle over the repeating cycle. Values exclude runout and deflection.",
            );
            value(
                ui,
                "Peak pin load",
                format!("{:.1} N", g.stresses(d, b.p.spec.peak).0),
            );
            value(
                ui,
                "Mechanical screen",
                format!("{:.2} N·m", g.capacity.min(g.pin_limit)),
            );
            toggle(ui, &mut b.p.locks.reducer, "Lock reducer for search");
        }
        Rotor | Stator | Winding | Magnet => {
            field(
                ui,
                "Stator radius",
                &mut d.radius,
                27.0..=80.,
                0.25,
                "mm",
                2,
            );
            field(ui, "Radial gap", &mut d.gap, 0.1..=3., 0.01, "mm", 2);
            section(ui, "Stack length   /   mm");
            choose(
                ui,
                "stack",
                &mut d.stack,
                &[(10, "10"), (20, "20"), (30, "30"), (40, "40")],
            );
            section(ui, "Slot count");
            choose(
                ui,
                "slots",
                &mut d.slots,
                &[(12, "12"), (18, "18"), (24, "24")],
            );
            field(ui, "Magnet poles", &mut d.poles, 8..=32, 0.2, "pcs", 0);
            field(ui, "Turns per coil", &mut d.turns, 1..=60, 0.15, "", 0);
            field(ui, "Parallel strands", &mut d.strands, 1..=15, 0.12, "", 0);
            choose(
                ui,
                "awg",
                &mut d.awg,
                &[(20, "20 AWG"), (22, "22 AWG"), (24, "24 AWG")],
            );
            choose(
                ui,
                "termination",
                &mut d.delta,
                &[(false, "Wye"), (true, "Delta")],
            );
            toggle(ui, &mut b.p.locks.motor, "Lock motor geometry");
            toggle(ui, &mut b.p.locks.winding, "Lock winding");
            section(ui, "Winding schedule");
            let phases = m
                .phase
                .iter()
                .map(|&p| match p {
                    1 => "A+",
                    2 => "B+",
                    3 => "C+",
                    -1 => "A−",
                    -2 => "B−",
                    _ => "C−",
                })
                .collect::<Vec<_>>();
            for line in phases.chunks(6) {
                ui.label(RichText::new(line.join("  ")).font(mono(13.)));
            }
            hint(
                ui,
                "Viewed from the output. Start at +X and count counterclockwise. Minus reverses coil direction.",
            );
            value(ui, "Copper fill", format!("{:.1}%", m.fill * 100.));
            value(
                ui,
                "Wire",
                format!("Ø{:.3} × {:.1} m", d.wire(), m.wire_len),
            );
            value(ui, "Winding factor", format!("{:.3}", m.winding_factor));
            value(ui, "Torque constant", format!("{:.4} N·m/A", m.kt));
            value(
                ui,
                "Back EMF at speed",
                format!("{:.2} V RMS", m.kt * b.p.spec.speed * RPM * g.ratio / 3.),
            );
            value(
                ui,
                "Resistance at 20 °C",
                format!("{:.2} mΩ", m.resistance * 1e3),
            );
            value(ui, "Inductance", format!("{:.1} µH", m.inductance * 1e6));
            value(ui, "Motor mass", format!("{:.0} g", m.mass() * 1e3));
        }
        Board => {
            choose(
                ui,
                "board",
                &mut d.driver,
                &[
                    (Driver::N1, "moteus n1"),
                    (Driver::R4, "r4.11"),
                    (Driver::Custom, "Custom"),
                ],
            );
            toggle(ui, &mut d.external, "External controller");
            toggle(ui, &mut b.p.locks.board, "Lock controller choice");
            if d.driver == Driver::Custom {
                let q = &mut d.custom;
                for (name, val, min, max) in [
                    ("Board width", &mut q.width, 10., 180.),
                    ("Board length", &mut q.length, 10., 180.),
                    ("Board height", &mut q.height, 1., 60.),
                    ("Connector keepout", &mut q.connector, 0., 50.),
                ] {
                    field(ui, name, val, min..=max, 0.2, "mm", 1);
                }
                field(
                    ui,
                    "Mount pitch X",
                    &mut q.pattern[0],
                    2.0..=170.,
                    0.2,
                    "mm",
                    1,
                );
                field(
                    ui,
                    "Mount pitch Y",
                    &mut q.pattern[1],
                    2.0..=170.,
                    0.2,
                    "mm",
                    1,
                );
                field(ui, "Min bus", &mut q.vmin, 0.0..=110., 1., "V", 1);
                field(ui, "Max bus", &mut q.vmax, 1.0..=120., 1., "V", 1);
                field(ui, "Continuous RMS", &mut q.rms, 0.1..=180., 0.2, "A", 1);
                field(ui, "Peak RMS", &mut q.pulse, 0.1..=250., 0.5, "A", 1);
                field(
                    ui,
                    "Peak duration",
                    &mut q.pulse_time,
                    0.01..=60.,
                    0.05,
                    "s",
                    2,
                );
                field(ui, "Power limit", &mut q.power, 1.0..=20000., 10., "W", 0);
                field(ui, "Loss fraction", &mut q.loss, 0.0..=0.5, 0.001, "", 3);
                field(ui, "Mass", &mut q.mass, 0.001..=1., 0.001, "kg", 3);
                let mut known = q.price.is_some();
                if toggle(ui, &mut known, "Known unit price") {
                    q.price = known.then_some(0.)
                }
                if let Some(x) = &mut q.price {
                    field(ui, "Unit price", x, 0.0..=10000., 1., "USD", 2);
                }
                hint(
                    ui,
                    "Custom outline assumes a centered magnetic encoder and four symmetric M3 mounting holes.",
                )
            } else {
                let q = d.board();
                value(
                    ui,
                    "Envelope",
                    format!("{} × {} × {} mm", q.width, q.length, q.height),
                );
                value(ui, "Bus range", format!("{}–{} V", q.vmin, q.vmax));
                value(ui, "Continuous RMS", format!("{:.2} A", q.rms));
                value(ui, "Peak RMS", format!("{:.2} A", q.pulse));
                value(ui, "Pulse allowance", format!("{:.2} s", q.pulse_time));
                value(ui, "Power cap", format!("{:.0} W", q.power));
                value(ui, "Loss assumption", format!("{:.1}%", q.loss * 100.));
                hint(
                    ui,
                    "Phase ratings converted from assumed sinusoidal amplitude. Verify pulse duration, mounting and thermal management.",
                )
            }
        }
        Bearing | Shaft => {
            choose(
                ui,
                "bearing",
                &mut d.large_bearing,
                &[(false, "6805 sealed"), (true, "6806 open")],
            );
            value(ui, "Output bore", format!("{} mm", d.bore()));
            value(ui, "Input shaft", "Ø8 mm");
            value(ui, "Input support", "2 × 688");
            field(
                ui,
                "Radial force",
                &mut b.p.conditions.radial_load,
                0.0..=1e5,
                5.,
                "N",
                0,
            );
            field(
                ui,
                "Axial force",
                &mut b.p.conditions.axial_load,
                0.0..=1e5,
                5.,
                "N",
                0,
            );
            toggle(ui, &mut b.p.locks.bearing, "Lock output bearing");
        }
        Housing | Fixing => {
            field(ui, "Wall thickness", &mut d.wall, 1.0..=10., 0.1, "mm", 1);
            field(
                ui,
                "Process tolerance",
                &mut b.p.conditions.process_mm,
                0.0001..=2.,
                0.001,
                "mm",
                4,
            );
            value(ui, "Outer diameter", format!("{:.2} mm", b.a.diameter));
            value(ui, "Axial stack", format!("{:.2} mm", b.a.depth));
            value(ui, "Installed mass", format!("{:.3} kg", b.a.mass));
            value(
                ui,
                "Volume density",
                format!("{:.2} N·m/L", b.eval.capacity / b.a.volume_l()),
            );
            value(ui, "Cover hardware", "M3 × 8");
        }
    }
    if !b.eval.failures.is_empty() {
        for s in &b.eval.failures {
            warn(ui, s)
        }
    }
    for (_, s) in b.a.warnings.iter().filter(|(g, _)| *g == sel) {
        hint(ui, s)
    }
    ui.separator();
    section(ui, "Assembly tree");
    for pair in Group::ALL.chunks(2) {
        let r = row(ui, 29.);
        let w = (r.width() - 5.) / 2.;
        for (k, &part) in pair.iter().enumerate() {
            let s = part.name(family);
            if cap(
                ui,
                &format!("tree{s}"),
                rect(r.left() + (w + 5.) * k as f32, r.top(), w, r.height()),
                s,
                if sel == part { On } else { Normal },
            )
            .clicked()
            {
                b.select(part)
            }
        }
    }
}
pub fn parts(ui: &mut Ui, b: &mut Bench) {
    let cost = &b.cost;
    section(ui, "Estimated unit cost");
    ui.label(RichText::new(format!("USD  {:.0} – {:.0}", cost.low, cost.high)).font(digits(26.)));
    if cost.unknown > 0 {
        warn(
            ui,
            format!("Partial cost · {} unpriced items", cost.unknown),
        )
    }
    hint(
        ui,
        format!(
            "{} unit build · excludes shipping, tax and tooling beyond setup. Prices as of {}.",
            b.p.conditions.quantity, b.p.catalog.observed
        ),
    );
    for kind in ["Purchased", "Make", "Consumables"] {
        let lines = cost.lines.iter().filter(|l| match kind {
            "Purchased" => l.basis != "Make",
            "Make" => l.basis == "Make" && l.label != "Consumables",
            _ => l.label == "Consumables",
        });
        let known = lines.clone().all(|l| l.unit.is_some());
        let sum = lines.map(|l| l.qty * l.unit.unwrap_or(0.)).sum::<f64>();
        value(
            ui,
            kind,
            format!("{}$ {sum:.2}", if known { "" } else { "Partial " }),
        );
    }
    if b.details {
        section(ui, "Manufacturing")
    }
    let mut inspect = None;
    if b.details {
        for (g, msg) in &b.a.warnings {
            let r = row(ui, 29.);
            if cap(
                ui,
                &format!("inspect{msg}"),
                r,
                g.name(b.p.design.family),
                Normal,
            )
            .clicked()
            {
                inspect = Some(*g)
            }
            hint(ui, msg)
        }
        field(
            ui,
            "Tolerance ±",
            &mut b.p.conditions.process_mm,
            0.0001..=2.,
            0.001,
            "mm",
            4,
        );
        field(
            ui,
            "Quantity",
            &mut b.p.conditions.quantity,
            1..=100000,
            1.,
            "pcs",
            0,
        );
    }
    ui.separator();
    for purchased in [true, false] {
        section(
            ui,
            if purchased {
                "Purchased & entered"
            } else {
                "Custom fabrication"
            },
        );
        for (i, l) in cost
            .lines
            .iter()
            .enumerate()
            .filter(|(_, l)| (!l.id.is_empty() || l.basis == "Entered") == purchased)
        {
            let key = format!("bom{i}{}", l.id);
            let open = b.price_item.as_ref() == Some(&key);
            let r = row(ui, 33.);
            let resp = ui
                .interact(r, ui.make_persistent_id(&key), Sense::click())
                .on_hover_cursor(CursorIcon::PointingHand);
            if open || resp.hovered() {
                fill(ui, r, 5, DECK)
            }
            left(
                ui,
                r.left() + 3.,
                r.center().y,
                if l.qty.fract() > 0. {
                    format!("{:.1}", l.qty)
                } else {
                    format!("{}×", l.qty)
                },
                mono(11.),
                FAINT,
            );
            left(ui, r.left() + 40., r.center().y, &l.label, bold(13.), INK);
            right(
                ui,
                r.right() - 6.,
                r.center().y,
                l.unit
                    .map(|x| format!("${:.2}", x * l.qty))
                    .unwrap_or("TBD".into()),
                mono(12.),
                INK,
            );
            line(ui, r.left_bottom(), r.right_bottom(), hex(0xdfe1dc));
            if resp.clicked() {
                b.price_item = if open { None } else { Some(key.clone()) };
                b.selected = Some(l.group)
            }
            if open {
                hint(ui, format!("{}   /   {}", l.basis, l.note));
                if let Some(p) = b.p.catalog.items.iter_mut().find(|p| p.id == l.id) {
                    ui.hyperlink_to(format!("Supplier · {} ↗", p.supplier), &p.url);
                    let mut known = p.price.is_some();
                    if toggle(ui, &mut known, "Price known") {
                        p.price = known.then_some(0.);
                        p.basis = "entered".into()
                    }
                    if let Some(v) = &mut p.price
                        && field(ui, "Each", v, 0.0..=1e6, 0.1, "USD", 2).changed()
                    {
                        p.basis = "entered".into()
                    }
                }
                let r = row(ui, 29.);
                if cap(ui, &format!("jump{i}"), r, "Inspect in assembly", Normal).clicked() {
                    inspect = Some(l.group)
                }
            }
        }
    }
    if let Some(g) = inspect {
        b.select(g)
    }
}
