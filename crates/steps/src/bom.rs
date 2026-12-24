use super::{bench::Bench, style::*};
use Keycap::*;
use bevy_egui::egui::*;
use steps_core::{Assembly, Design, Family, Group, Line};

#[derive(Clone, Copy, PartialEq, Default, Debug)]
pub enum Filter {
    #[default]
    Buy,
    Make,
    Other,
}

#[derive(Clone, Copy, PartialEq, Eq, PartialOrd, Ord)]
enum Section {
    Reducer,
    Motor,
    Supports,
    Electronics,
    Hardware,
    Work,
    Supplies,
}
impl Section {
    fn title(self) -> &'static str {
        match self {
            Self::Reducer => "Reducer",
            Self::Motor => "Motor",
            Self::Supports => "Shaft & housing",
            Self::Electronics => "Drive & feedback",
            Self::Hardware => "Fasteners",
            Self::Work => "Labor",
            Self::Supplies => "Consumables",
        }
    }
}
struct Entry<'a> {
    line: &'a Line,
    section: Section,
    name: &'static str,
    purpose: &'static str,
    spec: String,
}
impl Entry<'_> {
    fn filter(&self) -> Filter {
        if matches!(self.section, Section::Work | Section::Supplies) {
            Filter::Other
        } else if self.line.id.is_empty() {
            Filter::Make
        } else {
            Filter::Buy
        }
    }
    fn wire(&self) -> bool {
        self.line.group == Group::Winding && !self.line.id.is_empty()
    }
    fn lookup(&self) -> String {
        format!("{} · {}", self.name, self.spec)
    }
}

// The cost ledger owns quantities and prices. Interpret each line using its
// installation in this assembly, independently of the listing's trade name.
fn describe<'a>(l: &'a Line, d: &Design, a: &Assembly) -> Entry<'a> {
    use Section::*;
    let planetary = d.family == Family::Planetary;
    let bearing = |code: &str| format!("{code} · {}", l.note);
    let gear = |teeth| {
        format!(
            "{teeth} teeth · module {} · 20° · {} mm face",
            d.module_mm, d.face
        )
    };
    let board = a.board;
    let (section, name, purpose, spec) = match l.id {
        "688" => (
            Supports,
            "Input shaft bearing",
            "The pair supports the motor shaft. Dimensions are bore × outside diameter × width.",
            bearing("688-2RS"),
        ),
        "6805" | "6806" => (
            Supports,
            "Output bearing",
            "Supports the output carrier in the front cover. Dimensions are bore × outside diameter × width.",
            bearing(if d.large_bearing {
                "6806"
            } else {
                "SS6805-2RS"
            }),
        ),
        "clip" => (
            Supports,
            "Shaft retaining ring",
            "Keeps the output bearing in place on the carrier journal.",
            l.note.clone(),
        ),
        "608" => (
            Reducer,
            "Planet bearing",
            "Lets each planet gear turn on its axle. Dimensions are bore × outside diameter × width.",
            bearing("608-2RS"),
        ),
        "6002" => (
            Reducer,
            "Eccentric bearing",
            "Carries the cycloidal disc on the offset input journal. Dimensions are bore × outside diameter × width.",
            bearing("6002-2RS"),
        ),
        "d8" if planetary => (
            Reducer,
            "Planet axle pin",
            "Fits through the planet bearing and locates it on the carrier.",
            l.note.clone(),
        ),
        "d8" => (
            Reducer,
            "Output dowel pin",
            "Transfers rotation from the cycloidal disc to the output carrier.",
            l.note.clone(),
        ),
        "d4" => (
            Reducer,
            "Fixed ring pin",
            "Forms the stationary pin ring that engages the disc lobes.",
            l.note.clone(),
        ),
        "sun20" => (
            Reducer,
            "Sun gear",
            "Drives all planet gears from the motor shaft.",
            "S45C · 20 teeth · module 1 · 20° · Ø8 H7 bore · 10 mm face".into(),
        ),
        "sense" => (
            Electronics,
            "Encoder magnet",
            "The magnetic encoder reads this rotating target to measure shaft angle.",
            l.note.clone(),
        ),
        "m10" | "m20" => (
            Motor,
            "Rotor block magnet",
            "Fits inside the rotor bell. Alternate pole orientation around the circumference.",
            l.note.clone(),
        ),
        "w20" | "w22" | "w24" => (
            Motor,
            "Winding wire",
            "Enamelled copper forms the stator coils. Length includes all parallel strands.",
            format!(
                "{} AWG · Ø{:.3} mm bare · enamelled copper",
                d.awg,
                d.wire()
            ),
        ),
        "m3" => (
            Hardware,
            "Socket head screw",
            "Secures the covers and, when installed internally, the controller.",
            l.note.clone(),
        ),
        "spacer" => (
            Hardware,
            "Hex standoff",
            "Spaces the controller above the rear cover.",
            l.note.clone(),
        ),
        "n1" | "r4" => (
            Electronics,
            "Motor controller",
            "Drives the three motor phases and reads the magnetic encoder. Check mounting and connector clearance.",
            format!(
                "{} · {:.2} A RMS · {} × {} mm mounting",
                l.note, board.rms, board.pattern[0], board.pattern[1]
            ),
        ),
        _ => match l.label.as_str() {
            "Coil labor" => (
                Work,
                "Coil winding",
                "Labor estimate based on slot and turn counts.",
                format!(
                    "{} slots · {} turns per coil · {}",
                    d.slots,
                    d.turns,
                    if d.delta { "delta" } else { "star" }
                ),
            ),
            "Assembly" => (
                Work,
                "Final assembly",
                "Labor for installing the motor, reducer and electronics.",
                l.note.clone(),
            ),
            "Consumables" => (
                Supplies,
                "Assembly supplies",
                "Allowance for materials used during assembly.",
                l.note.clone(),
            ),
            _ => match l.group {
                Group::Board => (
                    Electronics,
                    "Custom controller",
                    "Your board and position sensor. Edit its footprint and cost in controller settings.",
                    format!(
                        "{} × {} × {} mm · {}–{} V · {} A RMS",
                        board.width, board.length, board.height, board.vmin, board.vmax, board.rms
                    ),
                ),
                Group::Housing => (
                    Supports,
                    "Shell and covers",
                    "Encloses the motor and locates the reducer and bearings.",
                    format!("Ø{:.2} mm · {} mm wall · 6061", a.diameter, d.wall),
                ),
                Group::Shaft => (
                    Supports,
                    "Stepped shaft",
                    "Connects the rotor to the reducer input.",
                    l.note.clone(),
                ),
                Group::Carrier => (
                    Reducer,
                    "Output carrier",
                    "Transfers reduced rotation to the load.",
                    format!("Ø{} mm journal · 6061", d.bore()),
                ),
                Group::Stator => (
                    Motor,
                    "Stator laminations",
                    "The insulated steel stack carries the windings.",
                    format!("Ø{:.2} × {} mm · {} slots", 2. * d.radius, d.stack, d.slots),
                ),
                Group::Rotor => (
                    Motor,
                    "Rotor bell",
                    "Holds the magnets and rotates around the stator.",
                    format!("Ø{:.2} mm · {} poles", a.motor.rotor_od, d.poles),
                ),
                Group::Input if planetary => (
                    Reducer,
                    "Sun gear",
                    "Transfers shaft rotation to the planet gears.",
                    gear(d.sun),
                ),
                Group::Stage if planetary => (
                    Reducer,
                    "Planet gear",
                    "Runs between the sun and fixed ring on a carrier pin.",
                    gear(d.planet),
                ),
                Group::Ring if planetary => (
                    Reducer,
                    "Internal ring gear",
                    "The stationary internal teeth guide the planets.",
                    gear(a.gear.ring_teeth),
                ),
                Group::Input => (
                    Reducer,
                    "Eccentric sleeve",
                    "Converts shaft rotation into orbital motion.",
                    format!("{} mm offset · Ø15 mm journal", d.eccentric),
                ),
                Group::Ring => (
                    Reducer,
                    "Ring pin support",
                    "Locates the stationary dowel pins around the disc.",
                    format!(
                        "{} pins · Ø{} mm pitch circle",
                        a.gear.ring_teeth, d.pin_circle
                    ),
                ),
                Group::Stage => (
                    Reducer,
                    "Cycloidal disc",
                    "Engages the fixed ring pins and turns the output dowels.",
                    format!(
                        "{} lobes · {} mm thick · {} mm relief",
                        d.lobes, d.disc, d.relief
                    ),
                ),
                _ => (
                    Supplies,
                    "Other materials",
                    "Review the project specification.",
                    l.note.clone(),
                ),
            },
        },
    };
    Entry {
        line: l,
        section,
        name,
        purpose,
        spec,
    }
}

pub fn filters(ui: &mut Ui, b: &mut Bench, area: Rect) {
    let mut bar = ui.new_child(UiBuilder::new().id_salt("bom").max_rect(area));
    if choose(
        &mut bar,
        "category",
        &mut b.bom_filter,
        &[
            (Filter::Buy, "Buy"),
            (Filter::Make, "Make"),
            (Filter::Other, "Labor + misc."),
        ],
    ) {
        b.price_item = None;
    }
}

fn entry_row(ui: &mut Ui, e: &Entry, key: &str, open: bool) -> bool {
    let p = palette(ui);
    let l = e.line;
    let qty = if e.wire() {
        format!("{:.2} m", l.qty)
    } else {
        format!("{}×", l.qty)
    };
    let total = l.unit.map_or_else(
        || "Unpriced".into(),
        |price| format!("${:.2}", price * l.qty),
    );
    let width = ui.available_width() - 16.;
    let amount = ui.painter().layout_no_wrap(total, mono(12.), p.ink);
    let title = ui.painter().layout(
        e.name.into(),
        bold(14.),
        p.ink,
        (width - amount.size().x - 12.).max(60.),
    );
    let subtitle = ui.painter().layout(
        e.spec.clone(),
        font(12.5),
        p.faint,
        (width - if e.wire() { 70. } else { 38. }).max(90.),
    );
    let r = row(ui, title.size().y + subtitle.size().y + 18.);
    let response = ui
        .interact(r, ui.make_persistent_id(key), Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand);
    if open {
        raised(ui, r, response.hovered());
    } else if response.hovered() {
        fill(ui, r, 4, p.cap);
    } else {
        line(ui, r.left_bottom(), r.right_bottom(), p.cut);
    }
    let at = r.left_top() + vec2(8., 6.);
    let sub = at + vec2(0., title.size().y + 2.);
    let mark = pos2(at.x + title.size().x + 10., at.y + 10.);
    if mark.x + 6. < r.right() - amount.size().x - 10. {
        let y = if open { -2. } else { 2. };
        ui.painter().add(Shape::line(
            vec![
                mark + vec2(-3.5, -y),
                mark + vec2(0., y),
                mark + vec2(3.5, -y),
            ],
            Stroke::new(1.2, p.faint),
        ));
    }
    ui.painter().galley(at, title, p.ink);
    ui.painter().galley(
        pos2(r.right() - 8. - amount.size().x, at.y + 2.),
        amount,
        p.ink,
    );
    ui.painter().galley(sub, subtitle, p.faint);
    right(ui, r.right() - 8., sub.y + 8., qty, mono(11.5), p.muted);
    response.clicked()
}

pub fn parts(ui: &mut Ui, b: &mut Bench) {
    let mut entries: Vec<_> = b
        .cost
        .lines
        .iter()
        .enumerate()
        .map(|(i, l)| (i, describe(l, &b.p.design, &b.a)))
        .filter(|(_, e)| e.filter() == b.bom_filter)
        .collect();
    entries.sort_by_key(|(_, e)| e.section);
    let sum = entries
        .iter()
        .filter_map(|(_, e)| e.line.unit.map(|v| e.line.qty * v))
        .sum::<f64>();
    let partial = entries.iter().any(|(_, e)| e.line.unit.is_none());
    let mut inspect = None;
    let cost = &b.cost;
    let r = row(ui, 29.);
    left(
        ui,
        r.left(),
        r.center().y,
        if cost.unknown > 0 {
            "Partial unit cost"
        } else {
            "Est. unit cost"
        },
        bold(14.),
        palette(ui).ink,
    );
    right(
        ui,
        r.right(),
        r.center().y,
        format!("${:.0} – ${:.0}", cost.low, cost.high),
        mono(16.),
        palette(ui).ink,
    );
    if cost.unknown > 0 {
        warn(ui, format!("{} unpriced lines excluded", cost.unknown));
    }
    value(
        ui,
        match b.bom_filter {
            Filter::Buy => "Purchased parts",
            Filter::Make => "Custom parts",
            Filter::Other => "Labor & supplies",
        },
        format!("{}${sum:.2}", if partial { "Partial " } else { "" }),
    );
    ui.add_space(6.);
    let mut section_now = None;
    for (i, e) in entries {
        if section_now != Some(e.section) {
            ui.add_space(4.);
            let r = row(ui, 24.);
            fill(ui, r, 3, palette(ui).low);
            left(
                ui,
                r.left() + 8.,
                r.center().y,
                e.section.title().to_uppercase(),
                mono(11.5),
                palette(ui).muted,
            );
            section_now = Some(e.section);
        }
        let l = e.line;
        let key = format!("bom{i}{}{}", l.id, e.name);
        let open = b.price_item.as_ref() == Some(&key);
        if entry_row(ui, &e, &key, open) {
            b.price_item = (!open).then_some(key);
            if e.filter() != Filter::Other {
                b.selected = Some(l.group);
            }
        }
        if !open {
            continue;
        }
        ui.push_id(i, |ui| {
            hint(ui, e.purpose);
            if l.basis == "Make" && l.note != e.spec {
                hint(ui, &l.note);
            }
            if let Some(p) = b.p.catalog.items.iter_mut().find(|p| p.id == l.id) {
                let mut known = p.price.is_some();
                if toggle(ui, &mut known, "Price known") {
                    p.price = known.then_some(0.);
                    p.basis = "entered".into();
                }
                if let Some(v) = &mut p.price
                    && field(
                        ui,
                        if e.wire() { "Per metre" } else { "Each" },
                        v,
                        0.0..=1e6,
                        0.1,
                        "USD",
                        2,
                    )
                    .changed()
                {
                    p.basis = "entered".into();
                }
                if known {
                    hint(
                        ui,
                        match l.basis {
                            "Listed" => "Catalog price",
                            "Entered" => "Your price",
                            _ => "Estimated allowance",
                        },
                    );
                }
            }
            if e.filter() != Filter::Other {
                let r = row(ui, 30.);
                let mid = r.center().x;
                if cap(
                    ui,
                    "copy",
                    Rect::from_min_max(r.min, pos2(mid - 3., r.bottom())),
                    "Copy specs",
                    Normal,
                )
                .clicked()
                {
                    let mut spec = e.lookup();
                    if l.basis == "Make" && l.note != e.spec {
                        spec.push_str(&format!(" · {}", l.note));
                    }
                    ui.ctx().copy_text(spec);
                    b.status = "Part specs copied".into();
                }
                if cap(
                    ui,
                    "inspect",
                    Rect::from_min_max(pos2(mid + 3., r.top()), r.max),
                    "Inspect part",
                    Normal,
                )
                .clicked()
                {
                    inspect = Some(l.group);
                }
            }
        });
        ui.add_space(6.);
    }
    hint(
        ui,
        format!(
            "USD per actuator · {} unit build · prices as of {}. Excludes shipping, tax and tooling beyond setup.",
            b.p.conditions.quantity, b.p.catalog.observed
        ),
    );
    if let Some(g) = inspect {
        b.select(g);
        b.editing = true;
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use steps_core::{Driver, Project};
    #[test]
    fn every_catalog_line_has_supplier_free_specs_and_a_role() {
        let p = Project::default();
        let mut seen = std::collections::HashSet::new();
        for family in [Family::Planetary, Family::Cycloidal] {
            for (driver, awg) in [(Driver::N1, 20), (Driver::R4, 22), (Driver::Custom, 24)] {
                let d = Design {
                    driver,
                    awg,
                    family,
                    sun: 20,
                    stack: 30,
                    large_bearing: awg == 20,
                    ..p.design
                };
                let a = Assembly::new(&d, &p.conditions);
                let bill = a.cost(&d, &p.conditions, &p.catalog);
                for l in &bill.lines {
                    let e = describe(l, &d, &a);
                    assert_ne!(e.name, "Other materials");
                    assert!(!e.purpose.is_empty() && !e.spec.is_empty());
                    if !l.id.is_empty() {
                        seen.insert(l.id);
                        let part = p.catalog.part(l.id);
                        assert!(!e.lookup().contains(&part.supplier));
                        assert!(!e.lookup().contains("https://"));
                        assert_eq!(e.filter(), Filter::Buy);
                    }
                    if l.id == "d8" {
                        assert_eq!(
                            e.name,
                            if family == Family::Planetary {
                                "Planet axle pin"
                            } else {
                                "Output dowel pin"
                            }
                        );
                    }
                    if e.wire() {
                        assert!(e.spec.contains(&format!("{awg} AWG")));
                    }
                }
            }
        }
        assert_eq!(seen.len(), p.catalog.items.len());
    }
}
