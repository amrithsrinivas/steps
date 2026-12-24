use super::{bench::*, inspector, plots, style::*};
use Keycap::*;
use bevy::prelude::{Local, ResMut, Result, Vec2 as V2};
use bevy_egui::{EguiContexts, egui::*};
use steps_core::Family;
fn header(ui: &mut Ui, b: &mut Bench, w: f32) {
    let short = w < 1110.;
    for i in 0..3 {
        let h = 11. + i as f32 * 6.;
        fill(
            ui,
            rect(22. + i as f32 * 8., 43. - h, 6., h),
            1,
            if i == 2 { ORANGE } else { INK },
        )
    }
    left(ui, 53., 31., "steps", bold(26.), INK);
    let mut x = 132.;
    for (label, width) in [("New", 47.), ("Open", 53.), ("Save", 49.), ("Save as", 65.)] {
        if cap(ui, label, rect(x, 16., width, 31.), label, Quiet).clicked() {
            match label {
                "New" => b.file(FileAction::New, false),
                "Open" => b.file(FileAction::Open, false),
                _ => b.save(label == "Save as"),
            }
        }
        x += width + 2.
    }
    if !short {
        line(ui, pos2(x + 10., 22.), pos2(x + 10., 42.), CUT);
        let file = b
            .path
            .as_ref()
            .and_then(|p| p.file_name())
            .and_then(|v| v.to_str())
            .unwrap_or("Untitled");
        let s = file
            .chars()
            .take(((w - 940.) / 9.).clamp(8., 32.) as usize)
            .collect::<String>();
        left(
            ui,
            x + 24.,
            32.,
            format!("{}{}", if b.dirty { "•  " } else { "" }, s),
            mono(12.),
            FAINT,
        )
    }
    if w >= 910. {
        for (i, label) in ["Undo", "Redo"].iter().enumerate() {
            if cap(
                ui,
                label,
                rect(w - 534. + i as f32 * 58., 16., 55., 31.),
                label,
                if (i == 0 && b.undo.is_empty()) || (i == 1 && b.redo.is_empty()) {
                    Disabled
                } else {
                    Normal
                },
            )
            .clicked()
            {
                b.undo(i == 1)
            }
        }
    }
    let r = rect(w - 393., 11., 375., 41.);
    socket(ui, r, 11);
    for (k, (tab, label)) in [
        (Tab::Spec, "Formulate"),
        (Tab::Design, "Design"),
        (Tab::Parts, "Parts"),
        (Tab::Sim, "Simulation"),
    ]
    .iter()
    .enumerate()
    {
        let rr = rect(r.left() + 3. + k as f32 * 92.6, 14., 91., 35.);
        if cap(
            ui,
            label,
            rr,
            label,
            if b.tab == *tab { On } else { Normal },
        )
        .clicked()
        {
            b.tab = *tab;
            b.playing = false;
        }
    }
}
fn lens(ui: &mut Ui, b: &Bench, r: Rect) {
    socket(ui, r, 11);
    let f = b.eval.passes();
    let color = if f { hex(0xb9e0c1) } else { hex(0xff9168) };
    let x = r.left() + 16.;
    let y = r.top();
    let end = r.right() - 14.;
    for i in 0..5 {
        for j in 0..3 {
            ui.painter().circle_filled(
                pos2(end - i as f32 * 5., y + 13. + j as f32 * 5.),
                1.,
                hex(0x6d6f70),
            );
        }
    }
    let (legend, amount, unit) = match b.tab {
        Tab::Spec => ("TARGET POWER", format!("{:.1}", b.p.spec.power()), "W"),
        Tab::Design => ("REDUCTION", format!("{:.2}", b.a.gear.ratio), ": 1"),
        Tab::Parts => ("COSTED ITEMS", format!("{:.0}", b.cost.total()), "USD"),
        Tab::Sim => (
            "SHAFT POWER",
            format!(
                "{:.1}",
                if !b.stale {
                    b.sample().map_or(b.eval.continuous.output, |s| s.p.output)
                } else {
                    b.eval.continuous.output
                }
            ),
            "W",
        ),
    };
    left(ui, x, y + 18., legend, mono(11.), hex(0xc9cbc8));
    let size = (37. - (amount.len() as f32 - 5.).max(0.) * 3.).max(19.);
    let txt = ui.painter().text(
        pos2(x - 1., y + 50.),
        Align2::LEFT_CENTER,
        amount,
        digits(size),
        MILK,
    );
    left(
        ui,
        txt.right() + 6.,
        y + 54.,
        unit,
        mono(13.),
        hex(0xff8059),
    );
    let status = if !b.a.issues.is_empty() || b.cycle.iter().any(|c| c.conflict().is_some()) {
        "CONFLICT"
    } else if f {
        "IN RANGE"
    } else {
        "OFF TARGET"
    };
    ui.painter()
        .circle_filled(pos2(end - 79., y + 53.), 3.2, color);
    right(ui, end, y + 53., status, mono(11.5), color);
}
fn inspector_panel(ui: &mut Ui, b: &mut Bench, r: Rect) {
    housing(ui, r);
    let x = r.left() + 17.;
    let rightx = r.right() - 17.;
    let w = rightx - x;
    let title = match b.tab {
        Tab::Spec => "Spec Formulator",
        Tab::Design => "Assembly",
        Tab::Parts => "Bill of materials",
        Tab::Sim => "Simulation",
    };
    left(ui, x, r.top() + 28., title, bold(21.), INK);
    right(
        ui,
        rightx,
        r.top() + 29.,
        format!("0{} / 04", b.tab as u8 + 1),
        mono(11.),
        FAINT,
    );
    lens(ui, b, rect(x, r.top() + 53., w, 82.));
    let bottom = r.bottom() - 16.;
    let area = Rect::from_min_max(pos2(x, r.top() + 146.), pos2(r.right() - 8., bottom - 57.));
    let before = b.p.clone();
    let rev = b.rev;
    let panel_id = match b.tab {
        Tab::Spec => format!("Spec/{}", b.comparing && b.results.is_some()),
        Tab::Design => format!("Design/{:?}", b.selected),
        Tab::Parts => format!("Parts/{}", b.details),
        Tab::Sim => format!("Sim/{}", b.run.is_some()),
    };
    panel(ui, area, &panel_id, |ui| match b.tab {
        Tab::Spec => inspector::spec(ui, b),
        Tab::Design => inspector::design(ui, b),
        Tab::Parts => inspector::parts(ui, b),
        Tab::Sim => plots::scope(ui, b),
    });
    if rev == b.rev && b.p != before {
        b.edited(before, ui.input(|i| i.pointer.primary_down()))
    }
    let btn = rect(x, bottom - 43., w, 43.);
    if let Some(kind) = b.job() {
        let (prog, candidate) = b.progress();
        let msg = if kind == JobKind::Sim {
            "Simulating".into()
        } else {
            candidate.map_or_else(
                || format!("Searching   {:.0}%", prog * 100.),
                |x| {
                    format!(
                        "{}   {:.1}%   ·   {:.0}%",
                        x.design.family.name(),
                        x.eval.efficiency * 100.,
                        prog * 100.
                    )
                },
            )
        };
        if cap(ui, "cancel", btn, &format!("{msg}    /    Cancel"), Dark).clicked() {
            b.cancel()
        }
        fill(ui, rect(x, bottom - 2., w * prog, 2.), 1, ORANGE)
    } else {
        let (label, action) = match b.tab {
            Tab::Spec if b.results.is_some() && !b.comparing => ("Compare results", 3),
            Tab::Spec if b.results.is_some() && b.comparing => ("Edit requirements", 3),
            Tab::Spec => ("Find best design", 0),
            Tab::Design => ("Compare designs", 0),
            Tab::Parts => (
                if b.details {
                    "Return to parts"
                } else {
                    "Review manufacturing"
                },
                1,
            ),
            Tab::Sim if b.run.is_some() => ("Inspect design", 4),
            Tab::Sim => ("Run simulation", 2),
        };
        if cap(
            ui,
            "primary",
            btn,
            label,
            if b.tab == Tab::Parts { Dark } else { Action },
        )
        .clicked()
        {
            match action {
                0 => {
                    b.tab = Tab::Spec;
                    b.comparing = true;
                    b.start(JobKind::Search)
                }
                1 => {
                    b.details = !b.details;
                    b.price_item = None
                }
                3 => b.comparing = !b.comparing,
                4 => {
                    b.tab = Tab::Design;
                    b.playing = false
                }
                _ => b.start(JobKind::Sim),
            }
        }
    }
}
fn lower(ui: &mut Ui, b: &mut Bench, r: Rect) {
    housing(ui, r);
    let top = r.top() + 10.;
    let x = r.left() + 11.;
    let w = r.width() - 22.;
    let n = if w > 685. { 5 } else { 4 };
    let gauge = rect(x, top, w, 74.);
    socket(ui, gauge, 10);
    let mut measures = vec![
        (
            "DIAMETER",
            format!("{:.1}", b.a.diameter),
            "mm",
            b.a.diameter > b.p.spec.diameter,
        ),
        (
            "THICKNESS",
            format!("{:.1}", b.a.depth),
            "mm",
            b.a.depth > b.p.spec.thickness,
        ),
        ("MASS", format!("{:.2}", b.a.mass), "kg", false),
        (
            "EFFICIENCY",
            if b.eval.settled {
                format!("{:.1}", b.eval.efficiency * 100.)
            } else {
                "—".into()
            },
            "%",
            !b.eval.settled,
        ),
        (
            "TORQUE DENSITY",
            format!("{:.2}", b.eval.density),
            "N·m/kg",
            false,
        ),
    ];
    if n == 4 {
        measures.remove(2);
    }
    let width = w / n as f32;
    for (i, (name, amount, unit, bad)) in measures.iter().enumerate() {
        let x = x + width * i as f32;
        if i > 0 {
            line(ui, pos2(x, top + 14.), pos2(x, top + 60.), hex(0x474a4b))
        }
        let px = if width < 130. { 9. } else { 16. };
        left(
            ui,
            x + px,
            top + 19.,
            name,
            mono(if width < 120. { 9.5 } else { 11. }),
            hex(0xc3c7c4),
        );
        let number = ui.painter().text(
            pos2(x + px - 1., top + 47.),
            Align2::LEFT_CENTER,
            amount,
            digits(if width < 123. { 20. } else { 26. }),
            if *bad { hex(0xff8157) } else { MILK },
        );
        left(
            ui,
            number.right() + 5.,
            top + 50.,
            unit,
            mono(if width < 125. { 9. } else { 11. }),
            hex(0xbbbfbc),
        );
    }
    let y = r.bottom() - 48.;
    let run = if w < 590. { 110. } else { 158. };
    if cap(
        ui,
        "run",
        rect(r.right() - 11. - run, y, run, 38.),
        if w < 590. {
            "Run sim"
        } else {
            "Run simulation"
        },
        if b.job().is_none() { Action } else { Disabled },
    )
    .clicked()
    {
        b.start(JobKind::Sim)
    }
    let linked = b.tab == Tab::Sim && b.sample().is_some() && !b.stale;
    if cap(
        ui,
        "play",
        rect(x, y, 67., 38.),
        if b.playing { "Pause" } else { "Play" },
        if b.playing { On } else { Normal },
    )
    .on_hover_text("Play or pause rotation · Space")
    .clicked()
    {
        if linked && b.playhead >= 1. {
            b.seek(0.)
        }
        b.playing = !b.playing
    }
    let val_x = x + 79.;
    let trail = w - run - 95.;
    let stop = if linked {
        1.
    } else {
        b.a.gear.ratio * std::f64::consts::TAU
    };
    let mut f = if linked { b.playhead } else { b.angle / stop };
    if !linked && !(0.0..=1.).contains(&f) {
        f = f.rem_euclid(1.)
    }
    let value = if linked {
        {
            let t = b.sample().unwrap_or_default().t;
            if t >= 100. {
                format!("{t:.0} s")
            } else {
                format!("{t:.2} s")
            }
        }
    } else {
        format!(
            "{:.0}°",
            if f < 0.5 / 360. {
                0.
            } else {
                b.a.gear.direction * f * 360.
            }
        )
    };
    left(ui, val_x, y + 18., value, mono(12.), INK);
    let rail = rect(val_x + 61., y + 1., (trail - 134.).max(54.), 36.);
    for i in 0..=40 {
        let x = rail.left() + rail.width() * i as f32 / 40.;
        line(
            ui,
            pos2(x, rail.center().y - 10.),
            pos2(x, rail.center().y - if i % 5 == 0 { 3. } else { 7. }),
            FAINT,
        );
    }
    let track = rect(rail.left(), rail.center().y, rail.width(), 5.);
    fill(ui, track, 2, hex(0x444644));
    let thumb = pos2(track.left() + track.width() * f as f32, track.center().y);
    fill(
        ui,
        rect(
            track.left(),
            track.top(),
            track.width() * f as f32,
            track.height(),
        ),
        2,
        ORANGE,
    );
    ui.painter().circle_filled(thumb, 9., INK);
    ui.painter().circle_filled(thumb, 4., MILK);
    let rsp = ui
        .interact(
            rail,
            ui.make_persistent_id("timeline"),
            Sense::click_and_drag(),
        )
        .on_hover_cursor(CursorIcon::ResizeHorizontal);
    if (rsp.dragged() || rsp.clicked())
        && let Some(p) = rsp.interact_pointer_pos()
    {
        b.playing = false;
        f = ((p.x - rail.left()) / rail.width()).clamp(0., 1.) as f64;
        if linked {
            b.seek(f)
        } else {
            b.angle = stop * f
        }
    }
    if rsp.has_focus() {
        let k = ui.input(|i| {
            if i.key_pressed(Key::ArrowLeft) {
                -1.
            } else if i.key_pressed(Key::ArrowRight) {
                1.
            } else {
                0.
            }
        });
        if k != 0. {
            b.playing = false;
            f = (f + k / 360.).clamp(0., 1.);
            if linked {
                b.seek(f)
            } else {
                b.angle = f * stop
            }
        }
    }
    if cap(
        ui,
        "speed",
        rect(rail.right() + 11., y + 3., 59., 31.),
        &format!("{}×", b.speed),
        Normal,
    )
    .on_hover_text(if linked && b.segment == steps_core::Segment::Sustained {
        "Fraction of the full warmup per second"
    } else {
        "Playback speed"
    })
    .clicked()
    {
        b.speed = if b.speed < 0.1 {
            0.1
        } else if b.speed < 0.25 {
            0.25
        } else if b.speed < 0.5 {
            0.5
        } else if b.speed < 1. {
            1.
        } else {
            0.05
        }
    }
}
fn viewport(ui: &mut Ui, b: &mut Bench, r: Rect, window: Rect) {
    let x = r.left() + 18.;
    let top = r.top() + 20.;
    let deck = ui.painter();
    deck.rect_stroke(r, 14, Stroke::new(1.5, hex(0xa8aba7)), StrokeKind::Inside);
    edge(ui, r.shrink(2.), 13, Color32::from_black_alpha(12));
    for i in 0..=32 {
        let y = r.top() + 70. + (r.height() - 150.) * i as f32 / 32.;
        for side in [false, true] {
            let s = if side { r.right() - 7. } else { r.left() + 7. };
            line(
                ui,
                pos2(s, y),
                pos2(
                    s + if side { -1. } else { 1. } * if i % 4 == 0 { 7. } else { 3. },
                    y,
                ),
                hex(0xacafac),
            )
        }
    }
    let label = if b.p.design.family == Family::Planetary {
        "Planetary"
    } else {
        "Cycloidal"
    };
    left(
        ui,
        x,
        top + 3.,
        format!("{}    /    {:.2} : 1", label, b.a.gear.ratio),
        bold(18.),
        INK,
    );
    left(
        ui,
        x,
        top + 26.,
        format!(
            "{}S  {}P   ·   {} TURNS   ·   {} AWG",
            b.p.design.slots, b.p.design.poles, b.p.design.turns, b.p.design.awg
        ),
        mono(if r.width() < 600. { 10.5 } else { 11.5 }),
        FAINT,
    );
    if cap(
        ui,
        "rotateCamera",
        rect(r.right() - 259., r.top() + 15., 58., 30.),
        if b.orbit { "Stop" } else { "Orbit" },
        if b.orbit { On } else { Normal },
    )
    .on_hover_text("Turn the view automatically · R")
    .clicked()
    {
        b.orbit = !b.orbit
    }
    for (i, (title, hover)) in [
        ("−", "Zoom out"),
        ("+", "Zoom in"),
        ("Fit", "Frame assembly · F"),
        ("Front", "Look along output axis"),
    ]
    .iter()
    .enumerate()
    {
        let w = if i == 3 { 56. } else { 35. };
        let start = r.right() - 195.;
        let key = rect(start + i as f32 * 40., r.top() + 15., w, 30.);
        if cap(ui, title, key, title, Normal)
            .on_hover_text(*hover)
            .clicked()
        {
            match i {
                0 => b.zoom = (b.zoom / 1.15).max(0.35),
                1 => b.zoom = (b.zoom * 1.15).min(5.),
                2 => b.frame(),
                _ => {
                    b.frame();
                    b.yaw = 0.;
                    b.pitch = 0.
                }
            }
        }
    }
    let interact = Rect::from_min_max(r.min + vec2(7., 58.), r.max - vec2(7., 62.));
    let resp = ui
        .interact(
            interact,
            ui.make_persistent_id("orbit"),
            Sense::click_and_drag(),
        )
        .on_hover_cursor(CursorIcon::Grab);
    if resp.dragged() {
        ui.ctx().set_cursor_icon(CursorIcon::Grabbing);
        b.orbit = false;
        let delta = resp.drag_delta();
        if resp.dragged_by(PointerButton::Secondary)
            || resp.dragged_by(PointerButton::Middle)
            || ui.input(|i| i.modifiers.shift)
        {
            b.pan += V2::new(delta.x, delta.y)
        } else {
            b.yaw -= delta.x * 0.009;
            b.pitch = (b.pitch + delta.y * 0.009).clamp(-1.55, 1.55)
        }
    }
    if resp.double_clicked() {
        b.frame()
    } else if resp.clicked()
        && let Some(at) = resp.interact_pointer_pos()
    {
        b.pick = Some(V2::new(at.x, at.y))
    }
    if resp.hovered() {
        let (scroll, zoom) = ui.input(|i| (i.smooth_scroll_delta().y, i.zoom_delta()));
        b.zoom = (b.zoom * (scroll * 0.003).exp() * zoom).clamp(0.35, 5.);
    }
    b.origin = V2::new(
        (interact.center().x + b.pan.x) / window.width(),
        1. - (interact.center().y + b.pan.y) / window.height(),
    );
    let size = b.a.diameter.max(b.a.depth) as f32 * 0.001;
    let explosion = if b.view == View::Exploded {
        b.separation * 0.191
    } else {
        0.
    };
    b.span = window.height()
        * ((size * 1.38 + explosion) / interact.width())
            .max((size * 1.30 + explosion * 0.33) / interact.height());
    if b.pan.length() > 0. || b.isolated.is_some() || !b.hidden.is_empty() || b.selected.is_some() {
        let status = if let Some(iso) = b.isolated {
            format!("Solo   /   {}", iso.name(b.p.design.family))
        } else if let Some(g) = b.selected {
            g.name(b.p.design.family).to_string()
        } else {
            "Reset view".into()
        };
        if cap(
            ui,
            "clear",
            rect(x, r.bottom() - 94., 148., 29.),
            &format!("{status}   ×"),
            Dark,
        )
        .clicked()
        {
            b.selected = None;
            b.isolated = None;
            b.hidden.clear();
            b.frame()
        }
    }
    let w = (r.width() - 38.).min(382.);
    let control = rect(r.center().x - w / 2., r.bottom() - 55., w, 40.);
    socket(ui, control, 11);
    for (i, (v, name)) in [
        (View::Assembled, "Housing"),
        (View::Internal, "Gearing"),
        (View::Motor, "Motor"),
        (View::Exploded, "Explode"),
    ]
    .iter()
    .enumerate()
    {
        let width = (w - 6.) / 4.;
        let key = rect(
            control.left() + 3. + i as f32 * width,
            control.top() + 3.,
            width - 1.5,
            34.,
        );
        if cap(ui, name, key, name, if b.view == *v { On } else { Normal }).clicked() {
            b.change_view(*v)
        }
    }
    if b.view == View::Exploded {
        let at = rect(r.right() - 164., r.bottom() - 95., 143., 29.);
        let mut child = ui.new_child(UiBuilder::new().max_rect(at).id_salt("spread"));
        child
            .add(Slider::new(&mut b.separation, 0.0..=1.8).show_value(false))
            .on_hover_text("Spread the components along the shaft");
    }
    if r.width() > 734. {
        left(ui, x, r.bottom() - 35., "DRAG  Orbit", mono(11.), FAINT);
        right(
            ui,
            r.right() - 17.,
            r.bottom() - 35.,
            "SHIFT  Pan",
            mono(11.),
            FAINT,
        );
    }
}
pub fn interface(
    mut contexts: EguiContexts,
    mut state: ResMut<Bench>,
    mut installed: Local<bool>,
) -> Result {
    let ctx = contexts.ctx_mut()?;
    if !*installed {
        install(ctx);
        *installed = true;
        return Ok(());
    }
    let b = &mut *state;
    let area = ctx.viewport_rect();
    let (w, h) = (area.width(), area.height());
    let ui = &mut Ui::new(
        ctx.clone(),
        "studio".into(),
        UiBuilder::new()
            .layer_id(LayerId::background())
            .max_rect(area),
    );
    let side = (w * 0.282).clamp(335., 412.);
    let view = rect(15., 65., w - side - 44., h - 247.);
    let bottom = rect(15., view.bottom() + 12., view.width(), 141.);
    let right_pane = rect(w - side - 15., 65., side, h - 94.);
    for border in [
        rect(0., 0., w, view.top()),
        rect(0., view.bottom(), w, h - view.bottom()),
        rect(0., view.top(), view.left(), view.height()),
        rect(view.right(), view.top(), w - view.right(), view.height()),
    ] {
        fill(ui, border, 0, DECK)
    }
    header(ui, b, w);
    viewport(ui, b, view, area);
    lower(ui, b, bottom);
    inspector_panel(ui, b, right_pane);
    let st = b
        .status
        .chars()
        .take(((w - 490.) / 7.5).max(32.) as usize)
        .collect::<String>();
    left(
        ui,
        21.,
        h - 14.,
        format!("R{:03}    /    {}", b.rev, st),
        mono(11.),
        if b.status.len() > 38 { ALERT } else { MUTED },
    );
    let count = b.a.warnings.len();
    let issues = rect(w - 190., h - 24., 168., 21.);
    if cap(
        ui,
        "warnings",
        issues,
        &format!("{count} process notes   ↗"),
        Quiet,
    )
    .clicked()
    {
        b.tab = Tab::Parts;
        b.details = true;
        b.playing = false
    }
    if w > 960. {
        right(
            ui,
            w - 202.,
            h - 14.,
            format!(
                "ESTIMATE   /   {:.1} ms   /   {} parts",
                b.frame_ms,
                b.cost.lines.len()
            ),
            mono(11.),
            FAINT,
        )
    }
    if let Some(action) = b.confirm {
        Window::new("Unsaved changes")
            .collapsible(false)
            .resizable(false)
            .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
            .show(ctx, |ui| {
                ui.label("Discard local changes to this project?");
                ui.horizontal(|ui| {
                    if ui.button("Keep editing").clicked() {
                        b.confirm = None
                    }
                    if ui.button("Save").clicked() {
                        b.save(false);
                    }
                    if ui.button("Discard").clicked() {
                        b.file(action, true)
                    }
                });
            });
    } else if !ctx.egui_wants_keyboard_input() {
        ctx.input(|i| {
            if i.modifiers.command {
                if i.key_pressed(Key::Z) {
                    b.undo(i.modifiers.shift)
                }
            } else if i.key_pressed(Key::R) {
                b.orbit = !b.orbit
            } else if i.key_pressed(Key::F) {
                b.frame()
            } else if i.key_pressed(Key::Space) {
                if b.playhead >= 1. {
                    b.seek(0.)
                }
                b.playing = !b.playing
            } else if i.key_pressed(Key::Escape) {
                b.cancel();
                b.orbit = false;
                b.isolated = None;
                b.selected = None;
                b.hidden.clear()
            }
        });
        if ctx.input(|i| i.modifiers.command && i.key_pressed(Key::S)) {
            b.save(ctx.input(|i| i.modifiers.shift))
        }
        if ctx.input(|i| i.modifiers.command && i.key_pressed(Key::O)) {
            b.file(FileAction::Open, false)
        }
    }
    Ok(())
}
