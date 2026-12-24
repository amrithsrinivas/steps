use crate::{bench::*, style::*};
use Keycap::*;
use bevy_egui::egui::*;
use steps_core::*;
fn series(s: Sample, k: usize) -> [f64; 3] {
    let p = s.p;
    match k {
        0 => [p.torque, s.requested, 0.],
        1 => [p.rpm, s.target_rpm, 0.],
        2 => [
            p.temperature.winding,
            p.temperature.iron,
            p.temperature.case,
        ],
        3 => [p.watts, p.output, p.watts - p.output],
        _ => [p.current, 0., 0.],
    }
}
pub fn scope(ui: &mut Ui, b: &mut Bench) {
    if b.run.is_none() || b.stale {
        section(
            ui,
            if b.stale {
                "Design changed"
            } else {
                "Dynamometer"
            },
        );
        hint(
            ui,
            if b.stale {
                "Previous results belong to a different revision. Run again for this assembly."
            } else {
                "Run the selected actuator under sustained load, a peak pulse and a dynamic load step."
            },
        );
        value(ui, "Sustained", format!("{:.2} N·m", b.p.spec.continuous));
        value(ui, "Speed", format!("{:.0} rpm", b.p.spec.speed));
        value(ui, "Peak", format!("{:.2} N·m", b.p.spec.peak));
        value(
            ui,
            "Pulse duration",
            format!("{:.2} s", b.p.conditions.seconds),
        );
        if b.stale {
            return;
        }
        section(ui, "Operating conditions");
        field(
            ui,
            "Supply voltage",
            &mut b.p.conditions.volts,
            6.0..=110.,
            0.5,
            "V",
            1,
        );
        field(
            ui,
            "Ambient",
            &mut b.p.conditions.ambient,
            -30.0..=100.,
            0.5,
            "°C",
            1,
        );
        field(
            ui,
            "Load inertia",
            &mut b.p.conditions.load_inertia,
            0.0..=10.,
            0.001,
            "kg·m²",
            4,
        );
        return;
    }
    if choose(
        ui,
        "segment",
        &mut b.segment,
        &[
            (Segment::Sustained, "Steady"),
            (Segment::Burst, "Peak"),
            (Segment::Motion, "Motion"),
        ],
    ) {
        b.playing = false;
        b.seek(0.);
    }
    let Some(sample) = b.sample() else {
        warn(
            ui,
            "Warm peak unavailable. The actuator did not reach a steady temperature at the requested load.",
        );
        return;
    };
    let mut seek = None;
    let r = b.run.as_ref().unwrap();
    let seg = b.segment;
    let trace = &r.trace[r.trace.partition_point(|x| (x.segment as u8) < seg as u8)
        ..r.trace.partition_point(|x| (x.segment as u8) <= seg as u8)];
    choose(
        ui,
        "quantity",
        &mut b.chart,
        &[(0, "N·m"), (1, "rpm"), (2, "°C"), (3, "W"), (4, "A")],
    );
    let k = b.chart;
    let duration = trace.last().unwrap().t;
    let pane = row(ui, 172.);
    inset(ui, pane);
    let graph = pane.shrink2(vec2(12., 16.));
    let graph = Rect::from_min_max(graph.min + vec2(0., 14.), graph.max - vec2(0., 10.));
    let n = [2, 2, 3, 3, 1][k];
    let colors = [
        palette(ui).blue,
        palette(ui).good,
        tone(ui, 0xffbc79, 0x955624),
    ];
    let (mut lo, mut hi) = (0_f64, 0.1_f64);
    for s in trace {
        for &v in series(*s, k).iter().take(n) {
            lo = lo.min(v);
            hi = hi.max(v)
        }
    }
    let to_x = |t: f64| graph.left() + graph.width() * (t / duration.max(0.0001)) as f32;
    let to_y = |v: f64| graph.bottom() - (graph.height() - 3.) * ((v - lo) / (hi - lo)) as f32;
    for i in 0..=5 {
        let x = graph.left() + i as f32 * graph.width() / 5.;
        let y = graph.top() + i as f32 * graph.height() / 5.;
        line(
            ui,
            pos2(x, graph.top()),
            pos2(x, graph.bottom()),
            palette(ui).deck,
        );
        line(
            ui,
            pos2(graph.left(), y),
            pos2(graph.right(), y),
            palette(ui).deck,
        );
    }
    let legends = [
        ["TORQUE", "TARGET", ""],
        ["SPEED", "TARGET", ""],
        ["COIL", "IRON", "CASE"],
        ["IN", "OUT", "LOSS"],
        ["RMS", "", ""],
    ];
    for j in 0..n {
        left(
            ui,
            graph.left() + j as f32 * 64.,
            pane.top() + 15.,
            legends[k][j],
            mono(11.),
            colors[j],
        );
        let mut pts: Vec<_> = trace
            .iter()
            .step_by((trace.len() / 500).max(1))
            .map(|s| pos2(to_x(s.t), to_y(series(*s, k)[j])))
            .collect();
        pts.push(pos2(
            to_x(duration),
            to_y(series(*trace.last().unwrap(), k)[j]),
        ));
        if k < 2 && j == 1 {
            ui.painter().extend(Shape::dashed_line(
                &pts,
                Stroke::new(1.25, colors[j]),
                4.,
                5.,
            ))
        } else {
            ui.painter().add(Shape::line(
                pts,
                Stroke::new(if j == 0 { 2. } else { 1.25 }, colors[j]),
            ));
        }
    }
    right(
        ui,
        graph.right(),
        pane.top() + 15.,
        format!("{hi:.1}"),
        mono(11.),
        palette(ui).ink,
    );
    let cx = graph.left() + graph.width() * b.playhead as f32;
    line(
        ui,
        pos2(cx, graph.top()),
        pos2(cx, graph.bottom()),
        palette(ui).ink,
    );
    ui.painter()
        .circle_filled(pos2(cx, to_y(series(sample, k)[0])), 3.8, palette(ui).ink);
    left(
        ui,
        graph.left(),
        pane.bottom() - 14.,
        format!("{:.3} s", duration * b.playhead),
        mono(11.5),
        palette(ui).ink,
    );
    right(
        ui,
        graph.right(),
        pane.bottom() - 14.,
        format!("{:.2} s", duration),
        mono(11.5),
        palette(ui).faint,
    );
    let scrub = ui
        .interact(
            pane,
            ui.make_persistent_id("trace"),
            Sense::click_and_drag(),
        )
        .on_hover_cursor(CursorIcon::ResizeHorizontal);
    if (scrub.dragged() || scrub.clicked())
        && let Some(pos) = scrub.interact_pointer_pos()
    {
        seek = Some(((pos.x - graph.left()) / graph.width()) as f64);
        b.playing = false;
    }
    let q = sample.p;
    if seg == Segment::Sustained {
        hint(
            ui,
            "Warmup replay is compressed. 0.1× covers one tenth of the trace per second.",
        )
    }
    if !q.limit.is_empty() {
        warn(ui, q.limit)
    }
    value(
        ui,
        "Torque",
        format!("{:.2} / {:.2} N·m", q.torque, sample.requested),
    );
    value(
        ui,
        if seg == Segment::Motion {
            "Actual speed"
        } else {
            "Imposed speed"
        },
        format!("{:.1} rpm", q.rpm),
    );
    value(ui, "RMS current", format!("{:.2} A", q.current));
    value(ui, "Winding", format!("{:.1} °C", q.temperature.winding));
    value(ui, "Stator", format!("{:.1} °C", q.temperature.iron));
    value(ui, "Case", format!("{:.1} °C", q.temperature.case));
    value(
        ui,
        "Input / shaft",
        format!("{:.1} / {:.1} W", q.watts, q.output),
    );
    value(ui, "Losses", format!("{:.2} W", q.watts - q.output));
    value(
        ui,
        "Efficiency",
        q.efficiency()
            .map(|v| format!("{:.1}%", v * 100.))
            .unwrap_or("Holding".into()),
    );
    if let Some(f) = r.first_limit {
        warn(
            ui,
            format!(
                "First limit · {} / {:.3} s / {}",
                f.segment.label(),
                f.t,
                f.p.limit
            ),
        )
    }
    if !r.evaluation.passes() {
        warn(ui, r.evaluation.reasons())
    }
    hint(
        ui,
        "Drag across the trace to inspect a sample. Motion uses a 15% preload and applies full load at 0.8 s. Steady and peak tests impose speed.",
    );
    section(ui, "Sensitivity at loaded speed");
    for multiplier in [0.8, 1.2] {
        let mut c = b.p.conditions;
        c.cooling = (c.cooling * multiplier).clamp(1., 100.);
        let a = Assembly::new(&b.p.design, &c);
        let cap = Model::new(&a, &b.p.design, &c).continuous_limit(b.p.spec.speed);
        value(
            ui,
            &format!("Air at {:.1} W/m²K", c.cooling),
            format!("{cap:.2} N·m"),
        );
    }
    section(ui, "Numerical checks");
    value(ui, "Thermal residual", format!("{:.2e} J", r.residual));
    value(
        ui,
        "Motion residual",
        format!("{:.2e} J", r.motion_energy_error),
    );
    value(
        ui,
        "Input / load",
        format!("{:.2} / {:.2} J", r.energy.input, r.energy.load),
    );
    value(
        ui,
        "Heat / kinetic",
        format!("{:.2} / {:.2} J", r.energy.heat, r.energy.kinetic),
    );
    value(ui, "Balance error", format!("{:.4} J", r.energy.residual()));
    if let Some(f) = r.first_limit {
        let part = match f.p.limit {
            "Reducer load" | "Stock sun endurance" => Group::Stage,
            "Winding temperature" => Group::Winding,
            "Magnet temperature" => Group::Magnet,
            _ => Group::Board,
        };
        if button(
            ui,
            &format!("Inspect {}", part.name(b.p.design.family)),
            Normal,
        ) {
            b.select(part)
        }
    }
    if let Some(t) = seek {
        b.seek(t)
    }
}

/// Resample only when the actuator, environment, or speed range changes.
#[derive(Default)]
pub struct Envelope {
    key: Option<(Design, Conditions, f64)>,
    values: Vec<f64>,
    top: f64,
}

impl Envelope {
    pub fn show(&mut self, ui: &mut Ui, b: &mut Bench, pane: Rect) {
        let spec = b.p.spec;
        let pane = pane.shrink2(vec2(12., 12.));
        let x = pane.left() + 13.;
        let end = pane.right() - 13.;
        let y = pane.top();
        let ink = hex(0xf2f6fb);
        let faint = hex(0xbecbd7);
        let grid = hex(0x343f4a);
        let trace = hex(0x91ccff);
        fill(ui, pane.translate(vec2(0., 1.)), 9, palette(ui).lip);
        fill(ui, pane, 9, hex(0x0c131c));
        fill(ui, pane.shrink(1.), 8, hex(0x141c27));
        edge(ui, pane.shrink(1.), 8, hex(0x222d39));
        left(ui, x, y + 22., "Continuous limit", bold(12.5), ink);
        right(
            ui,
            end - 32.,
            y + 22.,
            format!("{:.2}", b.eval.capacity),
            mono(16.),
            ink,
        );
        right(ui, end, y + 23., "N·m", mono(11.5), faint);
        let graph =
            Rect::from_min_max(pos2(x + 19., y + 43.), pos2(end - 12., pane.bottom() - 47.));
        let resp = ui
            .interact(
                graph.expand(5.),
                ui.make_persistent_id("operating point"),
                Sense::click_and_drag(),
            )
            .on_hover_cursor(CursorIcon::Crosshair)
            .on_hover_text("Drag to set continuous torque at the requested output speed");
        let xmax = (spec.speed.clamp(450., 30000.) / 150.).ceil() * 150.;
        let key = (b.p.design, b.p.conditions, xmax);
        if self.key != Some(key) {
            let model = Model::new(&b.a, &b.p.design, &b.p.conditions);
            self.values = (0..=48)
                .map(|i| model.continuous_limit(xmax * i as f64 / 48.))
                .collect();
            self.key = Some(key);
        }
        if !resp.dragged() || self.top <= 0. {
            self.top = self
                .values
                .iter()
                .copied()
                .fold(spec.continuous.clamp(1., 5000.), f64::max)
                .ceil();
        }
        let ymax = self.top;
        let px = |f: f64| graph.left() + f as f32 * graph.width();
        let py = |v: f64| graph.bottom() - (v / ymax).clamp(0., 1.) as f32 * graph.height();
        let p = ui.painter();
        let mut mesh = Mesh::default();
        let mut pts = Vec::new();
        for (i, &v) in self.values.iter().enumerate() {
            let at = pos2(px(i as f64 / 48.), py(v));
            pts.push(at);
            mesh.colored_vertex(at, hex(0x283848));
            mesh.colored_vertex(pos2(at.x, graph.bottom()), hex(0x222e3d));
            let k = 2 * i as u32;
            if k > 0 {
                mesh.add_triangle(k - 2, k - 1, k);
                mesh.add_triangle(k, k - 1, k + 1);
            }
        }
        p.add(mesh);
        for i in 0..=3 {
            let f = i as f64 / 3.;
            let xx = px(f);
            line(ui, pos2(xx, graph.top()), pos2(xx, graph.bottom()), grid);
            text(
                ui,
                pos2(xx, graph.bottom() + 11.),
                Align2::CENTER_CENTER,
                format!("{:.0}", xmax * f),
                mono(10.5),
                faint,
            );
        }
        let tick = (ymax / 2.).floor().max(1.);
        for j in 0..=2 {
            let v = tick * j as f64;
            if v > ymax {
                break;
            }
            let yy = py(v);
            line(ui, pos2(graph.left(), yy), pos2(graph.right(), yy), grid);
            right(
                ui,
                graph.left() - 7.,
                yy,
                format!("{v:.0}"),
                mono(10.5),
                faint,
            );
        }
        p.add(Shape::line(pts, Stroke::new(1.45, trace)));
        let at = pos2(px((spec.speed / xmax).clamp(0., 1.)), py(spec.continuous));
        let col = if spec.continuous <= b.eval.capacity {
            ink
        } else {
            hex(0xffab91)
        };
        p.extend(Shape::dashed_line(
            &[pos2(graph.left(), at.y), at, pos2(at.x, graph.bottom())],
            Stroke::new(1., col),
            3.,
            3.,
        ));
        p.circle(
            pos2(at.x, py(b.eval.capacity)),
            2.8,
            trace,
            Stroke::new(1., hex(0x141c27)),
        );
        p.circle(at, 4.6, col, Stroke::new(1.2, hex(0x141c27)));
        p.circle_filled(at, 1.6, hex(0x141c27));
        left(ui, x, pane.bottom() - 15., "N·m / rpm", mono(11.), faint);
        right(
            ui,
            end,
            pane.bottom() - 15.,
            format!("{:.1} W", spec.power()),
            mono(11.5),
            faint,
        );
        if (resp.dragged() || resp.clicked())
            && let Some(at) = resp.interact_pointer_pos()
        {
            let u = ((at.x - graph.left()) / graph.width()).clamp(0., 1.);
            let v = ((graph.bottom() - at.y) / graph.height()).clamp(0., 1.);
            b.p.spec.speed = (u as f64 * xmax).round().clamp(0.1, 30000.);
            b.p.spec.continuous = ((v as f64 * ymax * 10.).round() / 10.).clamp(0.1, 5000.);
        }
    }
}
