use super::{bench::*, drawing, inspector, plots, style::*};
use Keycap::*;
use bevy::prelude::{Local, ResMut, Result, Vec2 as V2};
use bevy_egui::{EguiContexts, egui::*};
use steps_core::Family;

fn icon(ui: &Ui, at: Pos2, color: Color32, paths: &[&[(f32, f32)]]) {
    for path in paths {
        ui.painter().add(Shape::line(
            path.iter().map(|&(x, y)| at + vec2(x, y)).collect(),
            Stroke::new(1.4, color),
        ));
    }
}
fn targets(b: &mut Bench) {
    b.tab = Tab::Spec;
    b.advanced = false;
    b.editing = false;
    b.alternatives = false;
    b.comparing = false;
    b.playing = false;
}

fn header(ui: &mut Ui, b: &mut Bench, w: f32) {
    let stacked = w < 820.;
    let pad = if stacked { 8. } else { 17. };
    let h = if stacked { 90. } else { 56. };
    let y = if stacked { 23. } else { 28. };
    shell(ui, rect(0., 0., w, h), true);
    let run = rect(
        w - pad - if stacked { 88. } else { 106. },
        h - 45.,
        if stacked { 88. } else { 106. },
        35.,
    );
    let left_tab = if stacked { pad } else { run.left() - 279. };
    let tools = rect(left_tab, h - 45., run.left() - left_tab - 8., 35.);
    let history_x = if stacked { w - 69. } else { tools.left() - 73. };
    let logo_size = 32.;
    let wordmark = pad + logo_size + 1.;
    motor_logo(
        ui,
        rect(pad - 3., y - logo_size * 0.5, logo_size, logo_size),
    );
    left(ui, wordmark, y - 1., "steps", bold(21.), palette(ui).ink);
    line(
        ui,
        pos2(wordmark + 65., y - 13.),
        pos2(wordmark + 65., y + 13.),
        palette(ui).cut,
    );
    let file = b
        .path
        .as_ref()
        .and_then(|p| p.file_name())
        .and_then(|s| s.to_str())
        .unwrap_or(NEW_PROJECT);
    let mut title = file.to_owned();
    let width = |s: &str| {
        ui.painter()
            .layout_no_wrap(s.into(), font(13.), palette(ui).ink)
            .size()
            .x
    };
    while width(&title) > history_x - wordmark - 152. && !title.is_empty() {
        title.pop();
    }
    if title != file {
        title.push('…')
    }
    if b.dirty {
        title.push_str(" •")
    }
    let r = rect(wordmark + 67., y - 15., width(&title) + 56., 30.);
    let menu = cap(ui, "project", r, "", Quiet).on_hover_text(format!("{file} · Project menu"));
    icon(
        ui,
        r.left_center() + vec2(14., 0.),
        palette(ui).faint,
        &[
            &[
                (-5., -7.),
                (1., -7.),
                (5., -3.),
                (5., 7.),
                (-5., 7.),
                (-5., -7.),
            ],
            &[(1., -7.), (1., -3.), (5., -3.)],
        ],
    );
    left(ui, r.left() + 28., y, title, font(13.), palette(ui).ink);
    chevron(ui, r.right_center() - vec2(13., 0.));
    Popup::menu(&menu).width(170.).show(|ui| {
        ui.set_width(158.);
        let (save, save_as) = if cfg!(target_arch = "wasm32") {
            ("Download", "Download as…")
        } else {
            ("Save", "Save as…")
        };
        for action in ["New", "Open…", save, save_as] {
            if ui.button(action).clicked() {
                match action {
                    "New" => b.file(FileAction::New, false),
                    "Open…" => b.file(FileAction::Open, false),
                    _ => b.save(action == save_as),
                }
                ui.close();
            }
        }
    });
    for (i, name) in ["Undo", "Redo"].iter().enumerate() {
        let r = rect(history_x + i as f32 * 32., y - 15., 30., 30.);
        let enabled = if i == 0 {
            !b.undo.is_empty()
        } else {
            !b.redo.is_empty()
        };
        if cap(ui, name, r, "", if enabled { Quiet } else { Disabled })
            .on_hover_text(*name)
            .clicked()
        {
            b.undo(i == 1)
        }
        let sign = if i == 0 { 1. } else { -1. };
        icon(
            ui,
            r.center(),
            if enabled {
                palette(ui).ink
            } else {
                tone(ui, 0x777e87, 0x98a5ad)
            },
            &[
                &[(-2. * sign, -7.), (-6. * sign, -3.), (-2. * sign, 1.)],
                &[
                    (-6. * sign, -3.),
                    (2. * sign, -3.),
                    (5. * sign, -2.),
                    (6. * sign, 0.),
                    (6. * sign, 3.),
                    (5. * sign, 5.),
                    (2. * sign, 6.),
                    (-2. * sign, 6.),
                ],
            ],
        );
    }
    seat(ui, tools);
    let width = (tools.width() - 6.) / 3.;
    for (i, (name, on, tip)) in [
        (
            "Design",
            b.tab == Tab::Design,
            "Assembly and component settings",
        ),
        (
            "Parts",
            b.tab == Tab::Parts,
            "Bill of materials and manufacturing",
        ),
        (
            "Compare",
            b.comparing && b.tab == Tab::Spec,
            "Compare reducer candidates",
        ),
    ]
    .into_iter()
    .enumerate()
    {
        let r = rect(
            tools.left() + 3. + i as f32 * width,
            tools.top() + 3.,
            width - 1.,
            tools.height() - 6.,
        );
        let resp = cap(ui, name, r, "", if on { Normal } else { Quiet }).on_hover_text(tip);
        center(
            ui,
            r,
            name,
            if on { bold(13.) } else { font(13.) },
            if on {
                palette(ui).ink
            } else {
                palette(ui).faint
            },
        );
        if resp.clicked() {
            if stacked {
                ui.ctx()
                    .data_mut(|d| d.insert_temp(Id::new("reveal inspector"), true));
            }
            targets(b);
            if !on {
                match name {
                    "Design" => b.tab = Tab::Design,
                    "Parts" => {
                        b.tab = Tab::Parts;
                        b.details = false;
                    }
                    _ => {
                        b.comparing = true;
                        if b.results.is_none() && b.job() != Some(JobKind::Search) {
                            b.start(JobKind::Search);
                        }
                    }
                }
            }
        }
    }
    let active = b.job().is_none();
    let resp = cap(
        ui,
        "evaluate",
        run,
        "",
        if active { Action } else { Disabled },
    )
    .on_hover_text("Run simulation · steady load, peak pulse and motion");
    let c = if active {
        Color32::WHITE
    } else {
        palette(ui).faint
    };
    icon(
        ui,
        run.left_center() + vec2(if stacked { 15. } else { 20. }, 0.),
        c,
        &[&[(-4., -6.), (6., 0.), (-4., 6.), (-4., -6.)]],
    );
    left(
        ui,
        run.left() + if stacked { 26. } else { 34. },
        run.center().y,
        "Evaluate",
        bold(13.),
        c,
    );
    if resp.clicked() {
        b.start(JobKind::Sim)
    }
}

fn inspector_panel(ui: &mut Ui, b: &mut Bench, r: Rect, curve: &mut plots::Envelope) {
    shell(ui, r, false);
    let overview = b.tab == Tab::Design && !b.editing;
    let plain = b.tab == Tab::Spec && !b.advanced && (!b.comparing || b.results.is_none());
    let title = match b.tab {
        Tab::Spec if b.advanced => "Settings & locks",
        Tab::Spec if !plain => "Compare reducers",
        Tab::Spec => "Design targets",
        Tab::Design if overview => "Assembly",
        Tab::Design => "Component settings",
        Tab::Parts if b.details => "Manufacturing",
        Tab::Parts => "Bill of materials",
        Tab::Sim => "Simulation",
    };
    let x = 16.;
    let y = r.top() + 22.;
    if !plain && !overview {
        let back = rect(7., y - 15., 30., 30.);
        if cap(ui, "targets", back, "", Quiet)
            .on_hover_text(if b.tab == Tab::Design && b.editing {
                "Back to assembly"
            } else {
                "Back to design targets"
            })
            .clicked()
        {
            if b.tab == Tab::Design && b.editing {
                b.editing = false
            } else if b.alternatives {
                b.alternatives = false
            } else {
                targets(b);
            }
        }
        icon(
            ui,
            back.center(),
            palette(ui).blue,
            &[&[(2., -5.), (-3., 0.), (2., 5.)]],
        );
    }
    left(
        ui,
        if plain || overview { x } else { 41. },
        y,
        title,
        bold(14.),
        palette(ui).ink,
    );
    if plain || overview {
        let settings = rect(r.right() - 45., y - 15., 32., 30.);
        if cap(ui, "settings", settings, "", Quiet)
            .on_hover_text(if overview {
                "Edit the selected component and assembly tree"
            } else {
                "Advanced settings, design locks and auto-search"
            })
            .clicked()
        {
            b.comparing = false;
            if overview {
                b.editing = true;
            } else {
                b.advanced = true;
            }
        }
        let c = settings.center();
        for (i, xx) in [-3., 3., -1.].iter().enumerate() {
            let at = c + vec2(0., i as f32 * 5. - 5.);
            line(ui, at - vec2(8., 0.), at + vec2(8., 0.), palette(ui).muted);
            ui.painter().circle(
                at + vec2(*xx, 0.),
                1.6,
                palette(ui).deck,
                Stroke::new(1., palette(ui).muted),
            );
        }
    }
    line(
        ui,
        pos2(0., y + 21.),
        pos2(r.right(), y + 21.),
        palette(ui).cut,
    );
    let state = rect(0., r.bottom() - 38., r.width(), 38.);
    let show_chart = plain || overview || (b.tab == Tab::Spec && b.comparing && !b.alternatives);
    let chart_h = (r.height() - 481.).clamp(145., 194.);
    let chart = rect(0., state.top() - chart_h, r.width(), chart_h);
    let end = if show_chart {
        chart.top()
    } else if b.tab == Tab::Parts {
        state.top() - 49.
    } else {
        state.top()
    };
    let mut area = Rect::from_min_max(pos2(x, r.top() + 53.), pos2(r.right() - 6., end - 2.));
    if b.tab == Tab::Parts && !b.details {
        crate::bom::filters(ui, b, rect(x, area.top(), r.width() - 2. * x, 33.));
        area.min.y += 41.;
    }
    let before = b.p.clone();
    let rev = b.rev;
    let id = match b.tab {
        Tab::Design if b.editing => format!("{title}/{:?}", b.selected),
        Tab::Spec if b.alternatives => "Alternatives".into(),
        Tab::Parts if !b.details => format!("parts/{:?}", b.bom_filter),
        Tab::Sim => format!("{title}/{}", b.run.is_some()),
        _ => title.to_string(),
    };
    panel(ui, area, &id, |ui| match b.tab {
        Tab::Spec => inspector::spec(ui, b),
        Tab::Design if overview => inspector::assembly(ui, b, area.height()),
        Tab::Design => inspector::design(ui, b),
        Tab::Parts if b.details => inspector::manufacturing(ui, b),
        Tab::Parts => crate::bom::parts(ui, b),
        Tab::Sim => plots::scope(ui, b),
    });
    if show_chart {
        curve.show(ui, b, chart);
    } else if b.tab == Tab::Parts
        && cap(
            ui,
            "manufacturing",
            rect(x, end + 5., r.width() - 2. * x, 34.),
            if b.details {
                "Return to parts"
            } else {
                "Review manufacturing"
            },
            Normal,
        )
        .clicked()
    {
        b.details = !b.details;
        b.price_item = None;
    }
    if rev == b.rev && b.p != before {
        b.edited(before, ui.input(|i| i.pointer.primary_down()));
    }
    if let Some(kind) = b.job() {
        let (progress, _) = b.progress();
        let msg = match kind {
            JobKind::Sim => "Simulating".into(),
            JobKind::Search | JobKind::Fix => format!("Searching  {:.0}%", 100. * progress),
        };
        if cap(ui, "cancel", state, &format!("{msg}     /     Cancel"), On).clicked() {
            b.cancel();
            b.comparing = false;
        }
        fill(
            ui,
            rect(0., state.top(), progress * r.width(), 2.),
            0,
            palette(ui).wash,
        );
    } else {
        let ok = b.eval.passes();
        let (bg, c) = if ok {
            (tone(ui, 0x303e42, 0xddeee7), palette(ui).good)
        } else {
            (tone(ui, 0x453636, 0xf8e6de), palette(ui).alert)
        };
        fill(ui, state, 0, bg);
        line(ui, state.left_top(), state.right_top(), palette(ui).cut);
        let center = state.left_center() + vec2(23., 0.);
        ui.painter().circle_stroke(center, 7., Stroke::new(1.4, c));
        if ok {
            icon(ui, center, c, &[&[(-3.5, 0.), (-1., 2.5), (3.5, -2.)]]);
        } else {
            text(ui, center, Align2::CENTER_CENTER, "!", bold(12.), c);
        }
        left(
            ui,
            39.,
            center.y,
            if ok {
                "Meets targets"
            } else if b.fix_ready {
                "No match found"
            } else {
                "Outside targets"
            },
            bold(12.5),
            c,
        );
        let mut reasons = state;
        if !ok {
            let fix = rect(state.right() - 94., state.top() + 5., 85., 28.);
            reasons.max.x = fix.left() - 3.;
            if cap(
                ui,
                "fix",
                fix,
                "Auto-fix",
                Normal,
            )
            .on_hover_text(if b.fix_ready {
                "Review the search and possible changes"
            } else {
                "Solve for these targets using unlocked components. Only apply a passing design."
            })
            .clicked()
            {
                b.auto_fix();
            }
        }
        let response = ui
            .interact(reasons, ui.make_persistent_id("reasons"), Sense::click())
            .on_hover_cursor(CursorIcon::PointingHand);
        icon(
            ui,
            reasons.right_center() - vec2(15., 0.),
            c,
            &[&[(-2., -5.), (3., 0.), (-2., 5.)]],
        );
        Popup::menu(&response)
            .align(RectAlign::TOP_START)
            .width(r.width() - 10.)
            .show(|ui| {
                ui.set_width(r.width() - 24.);
                section(ui, "Predicted performance");
                value(
                    ui,
                    "Continuous limit",
                    format!("{:.2} N·m", b.eval.capacity),
                );
                value(
                    ui,
                    "Delivered peak",
                    format!("{:.2} N·m", b.eval.peak.torque),
                );
                value(ui, "Diameter", format!("{:.2} mm", b.a.diameter));
                value(ui, "Thickness", format!("{:.2} mm", b.a.depth));
                for s in &b.eval.failures {
                    warn(ui, s);
                }
            });
    }
    line(ui, r.right_top(), r.right_bottom(), palette(ui).cut);
}
fn ratio(b: &Bench) -> String {
    let value = format!("{:.2}", b.a.gear.ratio);
    format!("{} : 1", value.trim_end_matches('0').trim_end_matches('.'))
}

fn metrics(ui: &Ui, b: &Bench, r: Rect) {
    shell(ui, r, false);
    let d = b.p.design;
    let spec = b.p.spec;
    let values = if b.view == View::Plan {
        let (input, output) = match d.family {
            Family::Planetary => (
                format!("{} T sun", d.sun),
                format!("{} × {} T", d.planets, d.planet),
            ),
            Family::Cycloidal => (
                format!("{} mm ecc.", d.eccentric),
                format!("{} lobes", d.lobes),
            ),
        };
        vec![
            ("REDUCTION", ratio(b), false),
            ("INPUT", input, false),
            ("OUTPUT", output, false),
            (
                if d.family == Family::Planetary {
                    "FACE WIDTH"
                } else {
                    "DISC WIDTH"
                },
                format!("{} mm", b.a.gear.width),
                false,
            ),
        ]
    } else {
        vec![
            (
                "DIAMETER",
                format!("{} mm", b.a.diameter),
                b.a.diameter > spec.diameter,
            ),
            (
                "THICKNESS",
                format!("{:.2} mm", b.a.depth),
                b.a.depth > spec.thickness,
            ),
            ("MASS", format!("{:.2} kg", b.a.mass), false),
            (
                "EFFICIENCY",
                if b.eval.settled {
                    format!("{:.1}%", b.eval.efficiency * 100.)
                } else {
                    "—".into()
                },
                !b.eval.settled,
            ),
        ]
    };
    let compact = r.height() > 80.;
    let cols = if compact { 2 } else { 4 };
    let step = r.width() / cols as f32;
    let row_h = if compact { r.height() / 2. } else { r.height() };
    for (i, (title, v, err)) in values.into_iter().enumerate() {
        let x = r.left() + step * (i % cols) as f32;
        let y = r.top() + row_h * (i / cols) as f32;
        if i % cols > 0 {
            line(
                ui,
                pos2(x, y + 3.),
                pos2(x, y + row_h - 3.),
                palette(ui).cut,
            );
            line(
                ui,
                pos2(x + 1., y + 3.),
                pos2(x + 1., y + row_h - 3.),
                palette(ui).lip,
            );
        }
        let x = x + if compact { 14. } else { (step * 0.10).min(24.) };
        left(
            ui,
            x,
            y + row_h / 2. - 10.,
            title,
            mono(11.),
            palette(ui).faint,
        );
        left(
            ui,
            x,
            y + row_h / 2. + 9.,
            v,
            mono(if step < 145. { 12.5 } else { 14. }),
            if err {
                palette(ui).alert
            } else {
                palette(ui).ink
            },
        );
    }
}

fn transport(ui: &mut Ui, b: &mut Bench, r: Rect) {
    shell(ui, r, false);
    let x = r.left() + 15.;
    let y = r.top() + 5.;
    let trail = r.width() - 115.;
    let linked = b.tab == Tab::Sim && b.sample().is_some() && !b.stale;
    if cap(
        ui,
        "play",
        rect(x, y + 3., 67., 32.),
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
    left(ui, val_x, y + 18., value, mono(12.), palette(ui).ink);
    let rail = rect(val_x + 61., y + 1., (trail - 134.).max(54.), 36.);
    let rsp = ui
        .interact(
            rail.expand2(vec2(9., 0.)),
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
    scale_track(ui, rail, f as f32, &rsp);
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
    let plan = b.view == View::Plan;
    let x = r.left() + if window.width() < 820. { 12. } else { 19. };
    let top = r.top() + 13.;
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
        if plan
            || resp.dragged_by(PointerButton::Secondary)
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
    } else if !plan
        && resp.clicked()
        && let Some(at) = resp.interact_pointer_pos()
    {
        b.pick = Some(V2::new(at.x, at.y))
    }
    if resp.hovered()
        && (window.width() >= 820. || ui.input(|i| i.modifiers.command || i.zoom_delta() != 1.))
    {
        let (scroll, zoom) = ui.input(|i| (i.smooth_scroll_delta().y, i.zoom_delta()));
        b.zoom = (b.zoom * (scroll * 0.003).exp() * zoom).clamp(0.35, 5.);
    }
    b.origin = V2::new(
        (interact.center().x + b.pan.x) / window.width(),
        1. - (interact.center().y + b.pan.y) / window.height(),
    );
    let size = b.a.diameter.max(b.a.depth) as f32 * 0.001;
    let explosion = if b.view == View::Exploded {
        b.separation * crate::scene::MAX_SPREAD * 0.213
    } else {
        0.
    };
    b.span = window.height()
        * ((size * 1.38 + explosion) / interact.width()).max(
            (size * if b.view == View::Cutaway { 1.04 } else { 1.21 } + explosion * 0.33)
                / interact.height(),
        );
    if plan {
        let click = if resp.clicked() && !resp.double_clicked() {
            resp.interact_pointer_pos()
        } else {
            None
        };
        if let Some(group) = drawing::paint(ui, b, r, click) {
            b.select(group);
        }
    }
    let name = match b.view {
        View::Plan => "Front  /  Reducer",
        View::Internal => "3D  /  Reducer",
        View::Assembled => "3D  /  Housing",
        View::Motor => "3D  /  Motor",
        View::Cutaway => "3D  /  Cutaway",
        View::Exploded => "3D  /  Exploded assembly",
    };
    let d = b.p.design;
    let subtitle = format!("{} · mm", d.family.name());
    left(ui, x, top + 7., name, mono(12.5), palette(ui).ink);
    left(ui, x, top + 25., subtitle, mono(11.5), palette(ui).faint);
    let bar = rect(r.right() - 112., top - 1., 94., 32.);
    face(ui, bar, palette(ui).deck, palette(ui).low, palette(ui).edge);
    for (i, tip) in ["Zoom out", "Fit to window · F", "Zoom in"]
        .iter()
        .enumerate()
    {
        let key = rect(bar.left() + 2. + i as f32 * 30., bar.top() + 2., 30., 28.);
        if i > 0 {
            line(
                ui,
                key.left_top() + vec2(0., 6.),
                key.left_bottom() - vec2(0., 6.),
                palette(ui).cut,
            );
        }
        if cap(ui, tip, key, "", Quiet).on_hover_text(*tip).clicked() {
            match i {
                0 => b.zoom = (b.zoom / 1.15).max(0.35),
                1 => b.frame(),
                _ => b.zoom = (b.zoom * 1.15).min(5.),
            }
        }
        let c = key.center();
        if i == 1 {
            for a in [-1., 1.] {
                for t in [-1., 1.] {
                    icon(
                        ui,
                        c,
                        palette(ui).ink,
                        &[&[(a * 2., t * 6.), (a * 6., t * 6.), (a * 6., t * 2.)]],
                    );
                }
            }
        } else {
            icon(ui, c, palette(ui).ink, &[&[(-5., 0.), (5., 0.)]]);
            if i == 2 {
                icon(ui, c, palette(ui).ink, &[&[(0., -5.), (0., 5.)]]);
            }
        }
    }
    if !plan {
        resp.context_menu(|ui| {
            if ui.button("Front view").clicked() {
                b.frame();
                b.yaw = 0.;
                b.pitch = 0.;
                ui.close();
            }
            if ui
                .button(if b.orbit {
                    "Stop orbit · R"
                } else {
                    "Orbit · R"
                })
                .clicked()
            {
                b.orbit = !b.orbit;
                ui.close();
            }
            if ui
                .button(if b.playing {
                    "Pause · Space"
                } else {
                    "Play · Space"
                })
                .clicked()
            {
                b.playing = !b.playing;
                ui.close();
            }
        });
    }
    if !plan && (b.isolated.is_some() || !b.hidden.is_empty()) {
        let title = if let Some(g) = b.isolated {
            format!("Solo · {}", g.name(d.family))
        } else if let Some(g) = b.selected {
            g.name(d.family).to_string()
        } else {
            "Show all".into()
        };
        if cap(
            ui,
            "clear",
            rect(x, r.bottom() - 90., 155., 29.),
            &format!("{title}   ×"),
            Normal,
        )
        .clicked()
        {
            b.selected = None;
            b.isolated = None;
            b.hidden.clear();
            b.frame();
        }
    }
    if !plan && r.width() > 540. && window.width() >= 820. {
        // Project the three model axes into the camera's right and up directions.
        let (sy, cy) = b.yaw.sin_cos();
        let (sp, cp) = b.pitch.sin_cos();
        let base = pos2(r.left() + 36., r.bottom() - 34.);
        for (name, u) in [
            ("X", vec2(cy, sy * sp)),
            ("Y", vec2(0., -cp)),
            ("Z", vec2(-sy, cy * sp)),
        ] {
            if u.length() > 0.28 {
                line(ui, base, base + u * 14., palette(ui).faint);
                text(
                    ui,
                    base + u * 14. + u.normalized() * 6.,
                    Align2::CENTER_CENTER,
                    name,
                    mono(9.5),
                    palette(ui).muted,
                );
            }
        }
        ui.painter().circle_filled(base, 1.6, palette(ui).ink);
        right(
            ui,
            r.right() - 16.,
            base.y,
            format!("{:.0}%", b.zoom * 100.),
            mono(11.),
            palette(ui).faint,
        );
    }
    let compact = window.width() < 820.;
    let factor = if compact { 0.78 } else { 1. };
    let width = 386. * factor + 8.;
    let control = rect(r.center().x - width / 2., r.bottom() - 51., width, 38.);
    face(
        ui,
        control,
        palette(ui).low,
        palette(ui).low,
        palette(ui).edge,
    );
    let mut at = control.left() + 4.;
    for (view, label, len) in [
        (View::Plan, "Plan", 51.),
        (View::Internal, "Gears", 58.),
        (View::Motor, "Motor", 60.),
        (View::Assembled, "Housing", 73.),
        (View::Cutaway, "Cutaway", 72.),
        (View::Exploded, "Explode", 72.),
    ] {
        let len = len * factor;
        let key = rect(at, control.top() + 4., len, 30.);
        if cap(
            ui,
            &format!("view/{label}"),
            key,
            "",
            if b.view == view { On } else { Quiet },
        )
        .clicked()
        {
            b.change_view(view);
        }
        let active = b.view == view;
        center(
            ui,
            key,
            label,
            match (active, compact) {
                (true, true) => bold(11.7),
                (false, true) => font(11.7),
                (true, false) => bold(12.5),
                _ => font(12.5),
            },
            if active {
                Color32::WHITE
            } else {
                palette(ui).ink
            },
        );
        at += len;
    }
}

// View-only adjustments never edit the actuator or invalidate simulation data.
fn inspection_rail(ui: &mut Ui, b: &mut Bench, r: Rect) {
    let (label, value, min, max, tip) = match b.view {
        View::Exploded => (
            "Spread",
            &mut b.separation,
            0,
            100,
            "Axial separation · 0% returns all components to their installed positions",
        ),
        View::Cutaway => (
            "Cut depth",
            &mut b.cut_depth,
            10,
            90,
            "Distance into the housing as a percentage of its diameter",
        ),
        _ => return,
    };
    shell(ui, r, true);
    let y = r.center().y;
    left(ui, r.left() + 16., y, label, bold(13.), palette(ui).ink);
    let rail = rect(
        r.left() + 82.,
        r.top() + 1.,
        r.width() - 183.,
        r.height() - 2.,
    );
    let hit = ui
        .interact(
            rail.expand2(vec2(9., 0.)),
            ui.id().with(label),
            Sense::click_and_drag(),
        )
        .on_hover_cursor(CursorIcon::ResizeHorizontal)
        .on_hover_text(tip);
    let mut percent = (*value * 100.).round() as i32;
    if (hit.dragged() || hit.clicked())
        && let Some(p) = hit.interact_pointer_pos()
    {
        percent = min + ((max - min) as f32 * (p.x - rail.left()) / rail.width()).round() as i32;
        hit.request_focus();
    }
    if hit.has_focus() {
        ui.input(|i| {
            if i.key_pressed(Key::Home) {
                percent = min
            }
            if i.key_pressed(Key::End) {
                percent = max
            }
            if i.key_pressed(Key::ArrowRight) {
                percent += 1
            }
            if i.key_pressed(Key::ArrowLeft) {
                percent -= 1
            }
        });
    }
    percent = percent.clamp(min, max);
    let entry = rect(r.right() - 89., y - 14., 51., 28.);
    let reset = rect(r.right() - 39., y - 15., 30., 30.);
    if cap(ui, "reset-rail", reset, "", Quiet)
        .on_hover_text(if min == 0 {
            "Return to installed positions"
        } else {
            "Reset to 44%"
        })
        .clicked()
    {
        percent = if min == 0 { 0 } else { 44 };
    }
    let c = reset.center();
    ui.painter().add(Shape::line(
        (0..=24)
            .map(|i| c + Vec2::angled(-2.52 + i as f32 * 0.22) * 6.)
            .collect(),
        Stroke::new(1.25, palette(ui).faint),
    ));
    icon(
        ui,
        c,
        palette(ui).faint,
        &[&[(-5., -7.), (-5., -3.), (-1., -3.)]],
    );

    let mut child = ui.new_child(UiBuilder::new().id_salt(label).max_rect(entry.shrink(2.)));
    child.style_mut().spacing.interact_size = vec2(40., 22.);
    child.style_mut().spacing.button_padding = vec2(1., 1.);
    child.visuals_mut().widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
    child
        .place(
            entry.shrink(2.),
            DragValue::new(&mut percent)
                .range(min..=max)
                .suffix("%")
                .speed(0.5),
        )
        .on_hover_text("Type a percentage or drag to adjust");
    *value = percent as f32 / 100.;
    let f = (percent - min) as f32 / (max - min) as f32;
    scale_track(ui, rail, f, &hit);
}
fn scale_track(ui: &Ui, rail: Rect, f: f32, hit: &Response) {
    let y = rail.center().y;
    for i in 0..=50 {
        let xx = rail.left() + rail.width() * i as f32 / 50.;
        line(
            ui,
            pos2(xx, y - 5.),
            pos2(xx, y - if i % 5 == 0 { 11. } else { 8. }),
            palette(ui).faint,
        );
    }
    let track = rect(rail.left(), y + 1., rail.width(), 5.);
    fill(ui, track.translate(vec2(0., 1.)), 2, palette(ui).lip);
    fill(ui, track, 2, palette(ui).well);
    fill(
        ui,
        rect(track.left(), track.top(), track.width() * f, 5.),
        2,
        palette(ui).faint,
    );
    let thumb =
        Rect::from_center_size(pos2(rail.left() + rail.width() * f, y + 2.), vec2(19., 24.));
    raised(ui, thumb, hit.hovered());
    if hit.has_focus() {
        edge(ui, thumb, 4, palette(ui).faint)
    }
    for i in [-4., 0., 4.] {
        let c = thumb.center() + vec2(i, 2.);
        line(ui, c - vec2(0., 4.), c + vec2(0., 4.), palette(ui).edge);
    }
    line(
        ui,
        thumb.center_top() + vec2(0., 2.),
        thumb.center_top() + vec2(0., 7.),
        palette(ui).faint,
    );
}

fn footer(ui: &mut Ui, b: &mut Bench, w: f32, h: f32) {
    let y = h - 15.;
    let p = palette(ui);
    fill(ui, rect(0., h - 30., w, 30.), 0, p.low);
    line(ui, pos2(0., h - 30.), pos2(w, h - 30.), p.cut);
    icon(
        ui,
        pos2(16., y),
        palette(ui).faint,
        &[
            &[
                (0., -6.),
                (5., -3.),
                (5., 3.),
                (0., 6.),
                (-5., 3.),
                (-5., -3.),
                (0., -6.),
            ],
            &[(-5., -3.), (0., 0.), (5., -3.)],
            &[(0., 0.), (0., 6.)],
        ],
    );
    let label = format!("{} · {}", b.p.design.family.name(), ratio(b));
    left(ui, 28., y, &label, mono(11.), palette(ui).faint);
    let s = b.p.spec;
    let load = format!("{:.2} N·m @ {:.0} rpm", s.continuous, s.speed);
    let compact = w < 820.;
    let load_x = if compact { 151. } else { 285. };
    let load_right = w - if compact { 209. } else { 330. };
    if ui
        .painter()
        .layout_no_wrap(load.clone(), mono(10.5), p.faint)
        .size()
        .x
        < load_right - load_x
    {
        left(ui, load_x, y, load, mono(10.5), palette(ui).faint);
    }
    if !compact {
        let c = b.p.conditions;
        left(
            ui,
            162.,
            y,
            format!("{} V · {} °C", c.volts, c.ambient),
            mono(11.),
            palette(ui).faint,
        );
        if cap(
            ui,
            "results",
            rect(w - 323., y - 12., 94., 24.),
            "Simulation",
            if b.tab == Tab::Sim { On } else { Quiet },
        )
        .clicked()
        {
            simulation(b);
        }
    }
    let msg = if compact {
        rect(3., y - 13., 134., 26.)
    } else {
        rect(420., y - 13., w - 750., 26.)
    };
    if !compact {
        let limit = (msg.width() / 7.) as usize;
        let text = if b.status.chars().count() > limit {
            format!(
                "{}…",
                b.status
                    .chars()
                    .take(limit.saturating_sub(1))
                    .collect::<String>()
            )
        } else {
            b.status.clone()
        };
        center(ui, msg, text, mono(11.), palette(ui).faint);
    }
    ui.interact(msg, ui.id().with("status"), Sense::hover())
        .on_hover_text(format!(
            "{} · Revision {} · {:.1} ms",
            b.status, b.rev, b.frame_ms
        ));
    let check = rect(w - 210., y - 13., 80., 26.);
    if cap(ui, "warnings", check, "", Quiet)
        .on_hover_text(format!("{} manufacturing notes", b.a.warnings.len()))
        .clicked()
    {
        if compact {
            ui.ctx()
                .data_mut(|d| d.insert_temp(Id::new("reveal inspector"), true));
        }
        targets(b);
        b.tab = Tab::Parts;
        b.details = true;
    }
    icon(
        ui,
        check.left_center() + vec2(13., 0.),
        palette(ui).faint,
        &[
            &[(-6., -5.), (-6., 5.), (6., 5.)],
            &[(-4., 1.), (-1., -3.), (2., 0.), (6., -5.)],
        ],
    );
    left(
        ui,
        check.left() + 25.,
        y,
        "Checks",
        font(12.),
        palette(ui).faint,
    );
    line(
        ui,
        pos2(w - 128., y - 8.),
        pos2(w - 128., y + 8.),
        palette(ui).cut,
    );
    let hint = if b.view == View::Plan {
        "Drag to pan"
    } else {
        "Drag to orbit"
    };
    let more = rect(w - 125., y - 13., 90., 26.);
    let resp = cap(ui, "view-help", more, "", Quiet).on_hover_text("Playback and view controls");
    center(
        ui,
        more,
        if b.playing { "Playing" } else { hint },
        mono(10.7),
        palette(ui).faint,
    );
    Popup::menu(&resp).align(RectAlign::TOP_END).show(|ui| {
        if ui.button("Simulation").clicked() {
            if compact {
                ui.ctx()
                    .data_mut(|d| d.insert_temp(Id::new("reveal inspector"), true));
            }
            simulation(b);
            ui.close();
        }
        if ui
            .button(if b.playing {
                "Pause · Space"
            } else {
                "Play · Space"
            })
            .clicked()
        {
            b.playing = !b.playing;
            ui.close();
        }
        if ui.button("Fit view · F").clicked() {
            b.frame();
            ui.close();
        }
        if b.view != View::Plan {
            if ui.button("Front view").clicked() {
                b.frame();
                b.yaw = 0.;
                b.pitch = 0.;
                ui.close();
            }
            if ui.button("Toggle orbit · R").clicked() {
                b.orbit = !b.orbit;
                ui.close();
            }
        }
    });
    let finish = rect(w - 33., y - 14., 30., 28.);
    let dark = ui.visuals().dark_mode;
    if cap(ui, "finish", finish, "", Quiet)
        .on_hover_text(if dark {
            "Switch to Paper"
        } else {
            "Switch to Graphite"
        })
        .clicked()
    {
        ui.ctx()
            .set_theme(if dark { Theme::Light } else { Theme::Dark });
    }
    let c = finish.center();
    if dark {
        ui.painter()
            .circle_stroke(c, 4., Stroke::new(1.1, palette(ui).faint));
        for i in 0..8 {
            let u = Vec2::angled(i as f32 * std::f32::consts::FRAC_PI_4);
            line(ui, c + u * 5., c + u * 6.5, palette(ui).faint);
        }
    } else {
        ui.painter().add(Shape::closed_line(
            (0..=20)
                .map(|i| c + Vec2::angled(i as f32 * 0.23) * 6.)
                .chain(
                    (0..=18)
                        .map(|i| c + vec2(5., -5.) + Vec2::angled(3.32 - i as f32 * 0.108) * 6.),
                )
                .collect(),
            Stroke::new(1.3, palette(ui).faint),
        ));
    }
}

fn simulation(b: &mut Bench) {
    let was_sim = b.tab == Tab::Sim;
    targets(b);
    if !was_sim {
        b.tab = Tab::Sim;
        if b.run.is_some() {
            b.seek(b.playhead);
        }
    }
}

pub fn interface(
    mut contexts: EguiContexts,
    mut clear: ResMut<bevy::prelude::ClearColor>,
    mut state: ResMut<Bench>,
    mut installed: Local<bool>,
    mut curve: Local<plots::Envelope>,
) -> Result {
    let ctx = contexts.ctx_mut()?;
    if !*installed {
        install(ctx);
        *installed = true;
        return Ok(());
    }
    let bg = if ctx.theme() == Theme::Dark {
        bevy::prelude::Color::srgb_u8(25, 33, 43)
    } else {
        bevy::prelude::Color::srgb_u8(234, 239, 240)
    };
    if clear.0 != bg {
        clear.0 = bg;
    }
    workspace(ctx, &mut state, &mut curve);
    Ok(())
}
fn fix_report(ctx: &Context, b: &mut Bench) {
    let s = b.p.spec;
    let limit = steps_core::drive_ceiling(&b.p);
    let report = b.results.as_ref().and_then(|r| r.proposal.as_ref());
    let mut apply = false;
    let mut settings = false;
    let mut board = false;
    let mut close = ctx.input(|i| i.key_pressed(Key::Escape));
    Window::new("No match found")
        .title_bar(false)
        .frame(Frame::window(&ctx.style_of(ctx.theme())).inner_margin(16))
        .collapsible(false)
        .resizable(false)
        .anchor(Align2::CENTER_CENTER, Vec2::ZERO)
        .show(ctx, |ui| {
            ui.set_width(372.);
            ui.label(RichText::new("No match found").font(bold(18.)));
            ui.add_space(7.);
            value(ui,"Continuous target",format!("{} N·m at {} rpm",s.continuous,s.speed));
            value(ui,"Required shaft power",format!("{:.1} W",s.power()));
            match limit {
                None=>warn(ui,format!("No available controller accepts the {} V bus with these locks.",b.p.conditions.volts)),
                Some(w) if s.power()>w=>{
                    value(ui,"Drive ceiling",format!("{w:.1} W"));
                    warn(ui,"The available drive cannot supply the requested power, even before motor and reducer losses.");
                }
                _=>{
                    hint(ui,"No simulated design passed all checks with your current limits and locks.");
                    if let Some(x)=b.results.as_ref().and_then(|r|r.choices.first()) {
                        section(ui,"Closest design");
                        warn(ui,x.eval.reasons());
                    }
                }
            }
            ui.add_space(5.);
            ui.separator();
            if let Some(option)=report {
                let t=option.spec;
                section(ui,"Simulated alternative");
                for (label,from,to,unit) in [
                    ("Min continuous",s.continuous,t.continuous,"N·m"),
                    ("Min peak",s.peak,t.peak,"N·m"),
                    ("Max diameter",s.diameter,t.diameter,"mm"),
                    ("Max thickness",s.thickness,t.thickness,"mm")
                ]{
                    if from!=to {
                        value(ui,label,format!("{from} to {to} {unit}"));
                    }
                }
                value(ui,"Reducer",option.design.family.name());
                if s.peak==t.peak {value(ui,"Min peak",format!("{} N·m",t.peak));}
                hint(ui,"All other requirements and locks stay unchanged.");
                ui.add_space(5.);
                apply=button(ui,"Apply alternative",Action);
            } else {
                hint(ui,"Your design and targets are unchanged. Review locked components and operating limits to expand the search.");
            }
            if limit.is_none_or(|w|s.power()>w) {
                let r=row(ui,32.);
                board=cap(ui,"controller",Rect::from_min_max(r.min,pos2(r.center().x-3.,r.bottom())),"Controller settings",Normal).clicked();
                settings=cap(ui,"limits",Rect::from_min_max(pos2(r.center().x+3.,r.top()),r.max),"Settings & locks",Normal).clicked();
            } else {
                settings=button(ui,"Settings & locks",Normal);
            }
            close|=button(ui,"Keep current design",Quiet);
        });
    if apply {
        b.apply_proposal();
    }
    if settings || board {
        targets(b);
        if board {
            b.select(steps_core::Group::Board);
        } else {
            b.advanced = true;
        }
        ctx.data_mut(|d| d.insert_temp(Id::new("reveal inspector"), true));
    }
    if close || settings || board || apply {
        b.show_fix = false;
    }
}

fn workspace(ctx: &Context, b: &mut Bench, curve: &mut plots::Envelope) {
    let area = ctx.viewport_rect();
    let (w, h) = (area.width(), area.height());
    let ui = &mut Ui::new(
        ctx.clone(),
        "studio".into(),
        UiBuilder::new()
            .layer_id(LayerId::background())
            .max_rect(area),
    );
    if b.confirm.is_some() || b.show_fix {
        ui.disable();
    }
    let stacked = w < 820.;
    let top = if stacked { 90. } else { 56. };
    let rail_h = if matches!(b.view, View::Cutaway | View::Exploded) {
        49.
    } else {
        0.
    };
    let time_h = if b.tab == Tab::Sim || b.playing || rail_h == 0. {
        48.
    } else {
        0.
    };
    let wide =
        b.tab == Tab::Parts || b.tab == Tab::Sim || b.editing || b.advanced || b.alternatives;
    let side = if wide {
        (w * 0.27).clamp(335., 375.)
    } else {
        (w * 0.277).clamp(260., 306.)
    }
    .round();
    let body = rect(0., top, w, h - top - 30.);
    let mut main = ui.new_child(
        UiBuilder::new()
            .id_salt("work")
            .max_rect(body)
            .layout(Layout::top_down(Align::Min)),
    );
    main.set_clip_rect(body);
    let mut work = |ui: &mut Ui, y: f32, view_h: f32, pane_h: f32| {
        let left = if stacked { 0. } else { side };
        let width = w - left;
        let view = rect(left, y, width, view_h);
        let stats = rect(
            left,
            view.bottom() + rail_h + time_h,
            width,
            if stacked { 92. } else { 71. },
        );
        let pane = if stacked {
            rect(0., stats.bottom(), w, pane_h)
        } else {
            rect(0., y, side, pane_h)
        };
        viewport(ui, b, view, area);
        if rail_h > 0. {
            inspection_rail(ui, b, rect(left, view.bottom(), width, rail_h));
        }
        if time_h > 0. {
            transport(ui, b, rect(left, view.bottom() + rail_h, width, time_h));
        }
        metrics(ui, b, stats);
        inspector_panel(ui, b, pane, curve);
    };

    if stacked {
        let view_h = (w * 0.875).clamp(355., 456.).min((h - 235.).max(355.));
        let controls = rail_h + time_h + 92.;
        let pane_h = (body.height() - view_h - controls).max(651.);
        let mut stack = ScrollArea::vertical();
        if ctx
            .data_mut(|d| d.remove_temp::<bool>(Id::new("reveal inspector")))
            .unwrap_or_default()
        {
            stack = stack.vertical_scroll_offset(
                (view_h + controls).min((view_h + controls + pane_h - body.height()).max(0.)),
            );
        }
        stack
            .id_salt("stack")
            .auto_shrink([false, false])
            .show(&mut main, |ui| {
                let (_, bounds) = ui.allocate_space(vec2(w, view_h + controls + pane_h));
                work(ui, bounds.top(), view_h, pane_h);
            });
    } else {
        work(
            &mut main,
            top,
            body.height() - 71. - rail_h - time_h,
            body.height(),
        );
    }
    header(ui, b, w);
    footer(ui, b, w, h);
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
                    if ui
                        .button(if cfg!(target_arch = "wasm32") {
                            "Download"
                        } else {
                            "Save"
                        })
                        .clicked()
                    {
                        b.save(false);
                    }
                    if ui.button("Discard").clicked() {
                        b.file(action, true)
                    }
                });
            });
    } else if b.show_fix {
        fix_report(ctx, b);
    } else if !ctx.egui_wants_keyboard_input() {
        ctx.input(|i| {
            if i.modifiers.command {
                if i.key_pressed(Key::Z) {
                    b.undo(i.modifiers.shift)
                }
            } else if i.key_pressed(Key::R) {
                if b.view == View::Plan {
                    b.change_view(View::Internal);
                }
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
                b.comparing = false;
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
}

#[cfg(test)]
mod tests {
    use super::*;
    use steps_core::Group;
    struct Screen {
        ctx: Context,
        b: Bench,
        curve: plots::Envelope,
        bounds: Rect,
    }
    impl Screen {
        fn new(w: f32, h: f32) -> Self {
            let ctx = Context::default();
            install(&ctx);
            let mut s = Self {
                ctx,
                b: Bench::default(),
                curve: plots::Envelope::default(),
                bounds: rect(0., 0., w, h),
            };
            s.frame(vec![]);
            s.frame(vec![]);
            s
        }
        fn frame(&mut self, events: Vec<Event>) {
            self.ctx
                .run_ui(
                    RawInput {
                        screen_rect: Some(self.bounds),
                        events,
                        ..Default::default()
                    },
                    |_| workspace(&self.ctx, &mut self.b, &mut self.curve),
                )
                .textures_delta
                .clear();
        }
        fn click(&mut self, x: f32, y: f32) {
            let pos = pos2(x, y);
            self.frame(vec![Event::PointerMoved(pos)]);
            for pressed in [true, false] {
                self.frame(vec![Event::PointerButton {
                    pos,
                    button: PointerButton::Primary,
                    pressed,
                    modifiers: Modifiers::default(),
                }]);
            }
            self.frame(vec![]);
        }
    }
    fn wait(b: &mut Bench) {
        let deadline = std::time::Instant::now() + std::time::Duration::from_secs(20);
        while b.job().is_some() {
            assert!(std::time::Instant::now() < deadline);
            b.poll();
            std::thread::sleep(std::time::Duration::from_millis(2));
        }
    }

    #[test]
    fn grouped_parts_and_price_edit() {
        let mut s = Screen::new(1024., 768.);
        s.click(758., 27.);
        assert_eq!(s.b.tab, Tab::Parts);
        s.click(160., 125.);
        assert_eq!(s.b.bom_filter, crate::bom::Filter::Make);
        s.click(250., 125.);
        assert_eq!(s.b.bom_filter, crate::bom::Filter::Other);
        s.click(70., 125.);
        assert_eq!(s.b.bom_filter, crate::bom::Filter::Buy);
        s.click(90., 322.);
        assert_eq!(s.b.selected, Some(Group::Bearing));
        assert!(s.b.price_item.is_some());
        s.click(299., 413.);
        assert_eq!(s.b.p.catalog.part("608").price, None);
        assert_eq!(s.b.cost.unknown, 1);
        s.b.undo(false);
        assert_eq!(s.b.cost.unknown, 0);
    }

    #[test]
    fn fix_applies_only_passing_design_within_limits() {
        use bevy::tasks::{AsyncComputeTaskPool, TaskPool};
        AsyncComputeTaskPool::get_or_init(TaskPool::default);
        let mut s = Screen::new(1024., 768.);
        s.b.autorank = false;
        s.b.p.locks.family = true;
        s.b.p.spec.diameter = 108.;
        s.b.p.spec.continuous = 4.;
        s.b.p.spec.speed = 300.;
        s.b.update_metrics();
        assert!(!s.b.eval.passes());
        let initial = s.b.p.clone();
        s.click(230., 719.);
        wait(&mut s.b);
        assert!(s.b.eval.passes());
        assert_eq!(s.b.p.conditions, initial.conditions);
        assert_eq!(s.b.p.spec, initial.spec);
        assert_eq!(s.b.p.design.family, initial.design.family);
        assert!(s.b.a.diameter <= 108.);
        assert!(s.b.dirty);
        s.b.undo(false);
        assert_eq!(s.b.p, initial);
    }

    #[test]
    fn continuous_edit_and_explicit_counteroffer() {
        use bevy::tasks::{AsyncComputeTaskPool, TaskPool};
        AsyncComputeTaskPool::get_or_init(TaskPool::default);
        let mut s = Screen::new(1024., 768.);
        let prev = s.b.p.clone();
        s.b.p.spec.continuous = 30.;
        s.b.p.spec.speed = 300.;
        s.b.edited(prev, false);
        assert_eq!(s.b.p.spec.peak, 30.);
        assert!(s.b.pending_opt.is_some());
        let initial = s.b.p.clone();
        s.b.pending_opt = Some(std::time::Instant::now() - std::time::Duration::from_secs(1));
        s.b.poll();
        wait(&mut s.b);
        assert_eq!(s.b.p, initial);
        assert!(s.b.fix_ready);
        assert!(!s.b.show_fix);
        s.click(230., 719.);
        assert!(s.b.show_fix);
        s.frame(vec![]);
        s.click(515., 492.);
        assert!(!s.b.show_fix);
        assert!(s.b.p.spec.continuous < 30.);
        assert_eq!(s.b.p.spec.speed, 300.);
        assert_eq!(s.b.p.spec.peak, 30.);
        assert_eq!(s.b.p.conditions, initial.conditions);
        assert!(s.b.eval.passes());
        assert!(s.b.pending_opt.is_none());
        s.b.undo(false);
        assert_eq!(s.b.p, initial);
        assert!(!s.b.fix_ready);
    }

    #[test]
    fn stacked_controls_and_inspector_scroll() {
        let mut s = Screen::new(500., 830.);
        let first = s.b.origin;
        s.click(399., 552.);
        assert_eq!(s.b.cut_depth, 0.9);
        s.click(476., 552.);
        assert_eq!(s.b.cut_depth, 0.44);
        s.click(372., 496.);
        assert_eq!(s.b.view, View::Exploded);
        s.click(82., 552.);
        assert_eq!(s.b.separation, 0.);
        s.click(399., 552.);
        assert_eq!(s.b.separation, 1.);
        s.click(315., 496.);
        assert_eq!(s.b.view, View::Cutaway);
        assert_eq!(s.b.cut_depth, 0.44);
        s.click(195., 62.);
        assert_eq!(s.b.tab, Tab::Parts);
        assert!(s.b.origin.y > first.y);
        s.click(71., 62.);
        assert_eq!(s.b.tab, Tab::Design);
        s.frame(vec![
            Event::PointerMoved(pos2(100., 340.)),
            Event::MouseWheel {
                unit: MouseWheelUnit::Point,
                delta: vec2(0., 1200.),
                modifiers: Modifiers::default(),
                phase: TouchPhase::Move,
            },
        ]);
        for _ in 0..75 {
            s.frame(vec![]);
        }
        assert!((s.b.origin.y - first.y).abs() < 0.01);
        assert!(!s.b.dirty);
    }
    #[test]
    fn compare_requires_an_explicit_choice_and_evaluate_uses_it() {
        use bevy::tasks::{AsyncComputeTaskPool, TaskPool};
        AsyncComputeTaskPool::get_or_init(TaskPool::default);
        let mut screen = Screen::new(1024., 768.);
        let original = screen.b.p.clone();
        screen.click(845., 28.);
        assert!(screen.b.comparing);
        wait(&mut screen.b);
        assert!(screen.b.results.is_some());
        assert!(screen.b.p == original);
        assert!(!screen.b.dirty);
        screen.frame(vec![]);
        screen.click(110., 275.);
        assert!(screen.b.p.design.family == Family::Cycloidal);
        let chosen = screen.b.p.clone();
        assert!(screen.b.dirty);
        screen.click(950., 28.);
        wait(&mut screen.b);
        assert!(screen.b.p == chosen);
        assert_eq!(screen.b.tab, Tab::Sim);
        assert!(screen.b.sample().is_some());
        assert_eq!(screen.b.view, View::Cutaway);
    }
    #[test]
    fn magnet_inspection_keeps_the_cutaway_and_can_reveal_the_coils() {
        let mut s = Screen::new(1024., 768.);
        s.click(86., 333.);
        assert_eq!(s.b.selected, Some(Group::Magnet));
        assert!(!s.b.editing);
        s.click(86., 333.);
        assert!(s.b.editing);
        s.click(292., 162.);
        assert!(s.b.hidden.contains(&Group::Magnet));
        assert_eq!(s.b.view, View::Cutaway);
        s.click(292., 162.);
        assert!(s.b.hidden.is_empty());
    }

    #[test]
    fn wide_assembly_and_finish() {
        let mut s = Screen::new(1024., 768.);
        s.click(106., 176.);
        assert_eq!(s.b.selected, Some(Group::Stage));
        assert!(!s.b.editing);
        s.click(106., 176.);
        assert!(s.b.editing);
        s.click(22., 79.);
        assert!(!s.b.editing);
        s.click(1007., 753.);
        assert_eq!(s.ctx.theme(), Theme::Light);
        s.click(1007., 753.);
        assert_eq!(s.ctx.theme(), Theme::Dark);
        assert!(!s.b.dirty);
    }
}
