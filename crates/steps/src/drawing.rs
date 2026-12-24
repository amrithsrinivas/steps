//! Orthographic section through the reducer. Model space is in mm, +Y up.
use crate::{bench::Bench, style::*};
use bevy_egui::egui::*;
use std::f64::consts::{PI, TAU};
use steps_core::{Family, Group, cycloid, involute};

struct Sheet {
    p: Painter,
    center: Pos2,
    scale: f32,
}

impl Sheet {
    fn offset(&self, x: f64, y: f64) -> Vec2 {
        vec2(x as f32, -y as f32) * self.scale
    }
    fn circle(&self, c: Pos2, r: f64, fill: Color32, stroke: Color32, w: f32) {
        self.p
            .circle(c, r as f32 * self.scale, fill, Stroke::new(w, stroke));
    }
    fn dashed(&self, r: f32, color: Color32, dash: f32, gap: f32) {
        let points: Vec<_> = (0..=360)
            .map(|i| self.center + Vec2::angled((i as f32).to_radians()) * r)
            .collect();
        self.p.extend(Shape::dashed_line(
            &points,
            Stroke::new(0.9, color),
            dash,
            gap,
        ));
    }
    // These radial profiles are star-shaped. A fan keeps the tooth spaces open.
    fn profile(&self, c: Pos2, outline: &[[f64; 2]], a: f64, fill: Color32, stroke: Color32) {
        let (s, k) = a.sin_cos();
        let mut mesh = Mesh::default();
        let mut points = Vec::with_capacity(outline.len());
        mesh.colored_vertex(c, fill);
        for (i, &[x, y]) in outline.iter().enumerate() {
            let p = c + self.offset(x * k - y * s, x * s + y * k);
            points.push(p);
            mesh.colored_vertex(p, fill);
            mesh.add_triangle(0, 1 + i as u32, 1 + ((i + 1) % outline.len()) as u32);
        }
        self.p.add(mesh);
        self.p
            .add(Shape::closed_line(points, Stroke::new(1.1, stroke)));
    }
    fn grid(&self, ui: &Ui, r: Rect) {
        self.p.rect_filled(r, 0, tone(ui, 0x17232e, 0xf9faf7));
        for vertical in [true, false] {
            let (a, b, c) = if vertical {
                (r.left(), r.right(), self.center.x)
            } else {
                (r.top(), r.bottom(), self.center.y)
            };
            let step = 25.;
            for i in ((a - c) / step).ceil() as i32..=((b - c) / step).floor() as i32 {
                let t = c + i as f32 * step;
                let color = if i % 5 == 0 {
                    tone(ui, 0x2a3a48, 0xdce4e7)
                } else {
                    tone(ui, 0x202f3c, 0xe9eeef)
                };
                if vertical {
                    self.p.vline(t, r.y_range(), Stroke::new(0.85, color));
                } else {
                    self.p.hline(r.x_range(), t, Stroke::new(0.85, color));
                }
            }
        }
    }
    fn dimensions(&self, ui: &Ui, b: &Bench, r: Rect, rad: f32) {
        let steel = tone(ui, 0x91a7bd, 0x617b93);
        let dark = palette(ui).ink;
        let c = self.center;
        let p = &self.p;
        let d = b.p.design;
        let max_d = b.p.spec.diameter;
        let limit = max_d as f32 * self.scale / 2.;
        let fits = max_d >= b.a.diameter;
        let col = if fits { steel } else { palette(ui).alert };
        let accent = if fits {
            palette(ui).blue
        } else {
            palette(ui).alert
        };
        for v in [Vec2::X, Vec2::Y] {
            let end = v * (rad + 15.);
            p.extend(Shape::dashed_line(
                &[c - end, c + end],
                Stroke::new(0.75, steel),
                11.,
                4.,
            ));
        }
        self.dashed(b.a.gear.pitch as f32 * self.scale, steel, 5., 3.);
        if limit > 0. && (limit - rad).abs() > 0.4 && limit < r.width().min(r.height()) {
            self.dashed(limit, col, 3., 4.);
            let at = c + vec2(-0.83, 0.558) * limit;
            let elbow = at + vec2(-23., 21.);
            let x = r.left() + 19.;
            if elbow.x > x + 69. && elbow.y < r.bottom() - 36. && elbow.y > r.top() + 65. {
                p.circle_filled(at, 2., col);
                p.add(Shape::line(
                    vec![at, elbow, pos2(x, elbow.y)],
                    Stroke::new(0.9, col),
                ));
                p.text(
                    pos2(x, elbow.y - 11.),
                    Align2::LEFT_CENTER,
                    format!("MAX Ø{max_d}"),
                    mono(11.),
                    col,
                );
            }
        }
        let y = c.y + rad + 20.;
        if y < r.bottom() - 54. {
            let label = format!("Ø {:.2}", b.a.diameter);
            let half = label.len() as f32 * 3.65 + 5.;
            for sign in [-1., 1.] {
                let x = c.x + sign * rad;
                p.vline(x, c.y + 3. ..=y + 5., Stroke::new(0.85, steel));
                p.line_segment(
                    [pos2(x, y), pos2(c.x + sign * half, y)],
                    Stroke::new(1., accent),
                );
                p.add(Shape::line(
                    vec![
                        pos2(x - 6. * sign, y - 2.),
                        pos2(x, y),
                        pos2(x - 6. * sign, y + 2.),
                    ],
                    Stroke::new(1.25, accent),
                ));
            }
            p.text(
                pos2(c.x, y),
                Align2::CENTER_CENTER,
                label,
                mono(12.),
                accent,
            );
        }
        let (u, label) = if d.family == Family::Planetary {
            (0.095, format!("{} T", d.sun))
        } else {
            (0.4, format!("{} LOBES", d.lobes))
        };
        let at = c + vec2(u, -u) * rad;
        let elbow = c + vec2(0.82, -0.82) * rad;
        let end = pos2(r.right() - 28., elbow.y);
        if elbow.x + 65. < end.x
            && elbow.y > r.top() + 69.
            && elbow.y < r.bottom() - 60.
            && r.contains(at)
        {
            p.add(Shape::line(vec![at, elbow, end], Stroke::new(0.9, steel)));
            p.circle_filled(at, 2., dark);
            p.text(
                end - vec2(0., 11.),
                Align2::RIGHT_CENTER,
                label,
                mono(11.5),
                dark,
            );
        }
    }
}

pub fn paint(ui: &Ui, b: &Bench, r: Rect, click: Option<Pos2>) -> Option<Group> {
    let steel = tone(ui, 0x91a7bd, 0x617b93);
    let dark = palette(ui).ink;
    let paper = tone(ui, 0x192631, 0xfcfdf9);
    let radius = (r.width() * 0.37).min((r.height() - 163.) * 0.5).max(32.) * b.zoom;
    let c = r.center() + vec2(b.pan.x, b.pan.y - 9.);
    let outer = b.a.diameter / 2.;
    let sheet = Sheet {
        p: ui.painter().with_clip_rect(r),
        center: c,
        scale: radius / outer as f32,
    };
    let s = &sheet;
    let d = &b.p.design;
    let g = &b.a.gear;
    let hit =
        |center: Pos2, mm: f64| click.is_some_and(|p| p.distance(center) <= mm as f32 * s.scale);
    let mut pick = None;
    let selected = b.selected.unwrap_or(Group::Input);
    let tint = |group, base| {
        if selected == group {
            palette(ui).wash
        } else {
            base
        }
    };
    let stroke = |group| {
        if selected == group {
            palette(ui).blue
        } else {
            dark
        }
    };
    s.grid(ui, r);
    s.circle(
        c,
        outer,
        tint(Group::Housing, tone(ui, 0x344758, 0xe2e8eb)),
        stroke(Group::Housing),
        1.4,
    );
    s.circle(c, outer - 1.2, Color32::TRANSPARENT, steel, 0.75);
    if hit(c, outer) {
        pick = Some(Group::Housing);
    }
    for i in 0..6 {
        let a = (i as f64 + 0.5) * TAU / 6.;
        let at = c + s.offset((outer - 3.1) * a.cos(), (outer - 3.1) * a.sin());
        s.circle(at, 1.65, paper, dark, 0.9);
    }
    let ring = g.outer / 2.;
    s.circle(
        c,
        ring,
        tint(Group::Ring, tone(ui, 0x41586c, 0xc6d2db)),
        stroke(Group::Ring),
        1.,
    );
    if hit(c, ring) {
        pick = Some(Group::Ring);
    }
    match d.family {
        Family::Planetary => {
            let phase = if d.planet.is_multiple_of(2) {
                0.
            } else {
                PI / g.ring_teeth as f64
            };
            let profile = |z, internal| involute(z, d.module_mm, d.backlash, internal);
            s.profile(
                c,
                &profile(g.ring_teeth, true),
                phase,
                paper,
                stroke(Group::Ring),
            );
            if hit(c, g.ring_teeth as f64 * d.module_mm / 2.) {
                pick = None;
            }
            s.profile(
                c,
                &profile(d.sun, false),
                b.angle,
                tint(Group::Input, tone(ui, 0x3a5265, 0xdde7ec)),
                stroke(Group::Input),
            );
            if hit(c, (d.sun + 2) as f64 * d.module_mm / 2.) {
                pick = Some(Group::Input);
            }
            let planet = profile(d.planet, false);
            for i in 0..g.count {
                let pose = g.pose(d, b.angle, i);
                let at = c + s.offset(pose.x, pose.y);
                s.profile(
                    at,
                    &planet,
                    pose.angle,
                    tint(Group::Stage, tone(ui, 0x2c404f, 0xedf1f2)),
                    stroke(Group::Stage),
                );
                if hit(at, (d.planet + 2) as f64 * d.module_mm / 2.) {
                    pick = Some(Group::Stage);
                }
                s.circle(at, 11., paper, dark, 1.);
                s.circle(at, 9.7, tone(ui, 0x304456, 0xe0e6ea), steel, 0.85);
                s.circle(at, 6., Color32::TRANSPARENT, steel, 1.);
                s.circle(at, 4., paper, dark, 1.);
                for v in [Vec2::X, Vec2::Y] {
                    s.p.line_segment([at - 5. * v, at + 5. * v], Stroke::new(0.8, steel));
                }
            }
        }
        Family::Cycloidal => {
            s.circle(c, g.pitch + 2., paper, dark, 1.);
            let pose = g.pose(d, b.angle, 0);
            let at = c + s.offset(pose.x, pose.y);
            s.profile(
                at,
                &cycloid(d, 512),
                pose.angle,
                tint(Group::Stage, tone(ui, 0x2c404f, 0xedf1f2)),
                stroke(Group::Stage),
            );
            if hit(at, g.pitch - 2.) {
                pick = Some(Group::Stage);
            }
            for n in 0..g.ring_teeth {
                let a = TAU * n as f64 / g.ring_teeth as f64;
                s.circle(
                    c + s.offset(g.pitch * a.cos(), g.pitch * a.sin()),
                    2.,
                    tone(ui, 0x546e85, 0xa7b7c5),
                    dark,
                    1.,
                );
            }
            for n in 0..g.count {
                let a = TAU * n as f64 / g.count as f64 + pose.angle;
                let v = s.offset(g.output_pitch * a.cos(), g.output_pitch * a.sin());
                s.circle(at + v, 4. + d.eccentric + d.relief, paper, dark, 1.);
                s.circle(
                    c + v,
                    4.,
                    tint(Group::Carrier, tone(ui, 0x47627a, 0xbac9d4)),
                    stroke(Group::Carrier),
                    1.,
                );
                if hit(c + v, 4.) {
                    pick = Some(Group::Carrier);
                }
            }
            s.circle(at, 16., paper, dark, 1.);
            s.circle(
                at,
                13.5,
                tint(Group::Input, tone(ui, 0x3d5265, 0xdbe4ec)),
                stroke(Group::Input),
                1.,
            );
            if hit(at, 16.) {
                pick = Some(Group::Input);
            }
        }
    }
    s.circle(c, 4., paper, dark, 1.);
    s.dimensions(ui, b, r, radius);
    pick
}
