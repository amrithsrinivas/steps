use bevy_egui::egui::*;
use std::ops::RangeInclusive;
pub const fn hex(v: u32) -> Color32 {
    Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8)
}
pub const INK: Color32 = hex(0x222426);
pub const FAINT: Color32 = hex(0x666966);
pub const MUTED: Color32 = hex(0x505551);
pub const MILK: Color32 = hex(0xf5f5f1);
pub const DECK: Color32 = hex(0xe9eae5);
pub const CUT: Color32 = hex(0xbec1bc);
pub const ORANGE: Color32 = hex(0xff5826);
pub const ALERT: Color32 = hex(0xb73616);
pub fn bold(s: f32) -> FontId {
    FontId::new(s, FontFamily::Name("strong".into()))
}
pub fn digits(s: f32) -> FontId {
    FontId::new(s, FontFamily::Name("numbers".into()))
}
pub fn font(s: f32) -> FontId {
    FontId::proportional(s)
}
pub fn mono(s: f32) -> FontId {
    FontId::monospace(s)
}
pub fn install(ctx: &Context) {
    let mut fs = FontDefinitions::default();
    let fallback = fs.families[&FontFamily::Proportional].clone();
    macro_rules! face {
        ($key:literal,$file:literal,$family:expr) => {
            fs.font_data.insert(
                $key.into(),
                FontData::from_static(include_bytes!(concat!(
                    "../../../assets/fonts/",
                    $file,
                    ".ttf"
                )))
                .into(),
            );
            let mut set = fallback.clone();
            set.insert(0, $key.into());
            fs.families.insert($family, set);
        };
    }
    face!("plex", "PlexSans", FontFamily::Proportional);
    face!("strong", "PlexStrong", FontFamily::Name("strong".into()));
    face!("mono", "PlexMono", FontFamily::Monospace);
    face!("numbers", "Oxanium", FontFamily::Name("numbers".into()));
    ctx.set_fonts(fs);
    ctx.set_theme(Theme::Light);
    ctx.global_style_mut(|s| {
        s.text_styles.insert(TextStyle::Body, font(14.));
        s.text_styles.insert(TextStyle::Button, bold(14.));
        s.text_styles.insert(TextStyle::Monospace, mono(14.));
        s.text_styles.insert(TextStyle::Heading, bold(20.));
        s.visuals = Visuals::light();
        s.visuals.override_text_color = Some(INK);
        s.spacing.item_spacing = vec2(7., 6.);
        s.spacing.interact_size = vec2(40., 28.);
        s.visuals.widgets.inactive.weak_bg_fill = DECK;
        s.visuals.widgets.inactive.bg_fill = hex(0xe2e4df);
        s.visuals.widgets.hovered.weak_bg_fill = hex(0xd9dcd7);
        s.visuals.widgets.active.weak_bg_fill = hex(0xffbba5);
        s.visuals.selection.bg_fill = hex(0xffbc98);
        s.visuals.selection.stroke = Stroke::new(1., INK);
        s.visuals.hyperlink_color = ALERT;
        s.visuals.extreme_bg_color = MILK;
        s.visuals.panel_fill = MILK;
        s.visuals.window_fill = MILK;
    })
}
pub fn rect(x: f32, y: f32, w: f32, h: f32) -> Rect {
    Rect::from_min_size(pos2(x, y), vec2(w, h))
}
pub fn text(ui: &Ui, at: Pos2, align: Align2, what: impl ToString, f: FontId, c: Color32) {
    ui.painter().text(at, align, what.to_string(), f, c);
}
pub fn left(ui: &Ui, x: f32, y: f32, s: impl ToString, f: FontId, c: Color32) {
    text(ui, pos2(x, y), Align2::LEFT_CENTER, s, f, c)
}
pub fn right(ui: &Ui, x: f32, y: f32, s: impl ToString, f: FontId, c: Color32) {
    text(ui, pos2(x, y), Align2::RIGHT_CENTER, s, f, c)
}
pub fn center(ui: &Ui, r: Rect, s: impl ToString, f: FontId, c: Color32) {
    text(ui, r.center(), Align2::CENTER_CENTER, s, f, c)
}
pub fn line(ui: &Ui, a: Pos2, b: Pos2, c: Color32) {
    ui.painter().line_segment([a, b], Stroke::new(1., c));
}
pub fn fill(ui: &Ui, r: Rect, round: u8, c: Color32) {
    ui.painter().rect_filled(r, round, c);
}
pub fn edge(ui: &Ui, r: Rect, round: u8, c: Color32) {
    ui.painter()
        .rect_stroke(r, round, Stroke::new(1., c), StrokeKind::Inside);
}
pub fn socket(ui: &Ui, r: Rect, rad: u8) {
    fill(ui, r.translate(vec2(0., 1.)), rad, Color32::WHITE);
    fill(ui, r, rad, hex(0x737572));
    fill(ui, r.shrink(1.), rad - 1, hex(0x252729))
}
pub fn housing(ui: &Ui, r: Rect) {
    fill(ui, r.translate(vec2(0., 3.)), 16, hex(0xb5b7b1));
    fill(ui, r, 16, MILK);
    edge(ui, r, 16, hex(0xb6b9b3));
    edge(ui, r.shrink(1.), 15, Color32::WHITE);
}
#[derive(Clone, Copy, PartialEq)]
pub enum Keycap {
    Normal,
    On,
    Action,
    Quiet,
    Dark,
    Disabled,
}
pub fn cap(ui: &mut Ui, id: &str, r: Rect, label: &str, style: Keycap) -> Response {
    let active = style != Keycap::Disabled;
    let mut resp = ui.interact(
        r,
        ui.make_persistent_id(id),
        if active {
            Sense::click()
        } else {
            Sense::hover()
        },
    );
    if active {
        resp = resp.on_hover_cursor(CursorIcon::PointingHand)
    }
    let down = resp.is_pointer_button_down_on();
    let hover = resp.hovered() && active;
    let on = style == Keycap::On;
    let (base, lip, txt) = match style {
        Keycap::Normal => (MILK, hex(0xb9bcb8), INK),
        Keycap::On => (hex(0x323538), hex(0x1e2021), MILK),
        Keycap::Action => (ORANGE, hex(0xb73411), INK),
        Keycap::Quiet => (Color32::TRANSPARENT, Color32::TRANSPARENT, INK),
        Keycap::Dark => (hex(0x37393b), hex(0x181a1c), MILK),
        Keycap::Disabled => (hex(0xe5e6e2), hex(0xd8dad6), hex(0x979b96)),
    };
    let top = r
        .shrink2(vec2(0.5, 1.))
        .translate(vec2(0., if down { 1. } else { -0.5 }));
    if style != Keycap::Quiet {
        fill(ui, r, 8, lip);
        fill(
            ui,
            top,
            8,
            if hover {
                base.lerp_to_gamma(Color32::WHITE, 0.12)
            } else {
                base
            },
        );
        edge(
            ui,
            top,
            8,
            if style == Keycap::Normal {
                hex(0xd0d3cc)
            } else {
                Color32::from_white_alpha(22)
            },
        );
    } else if hover {
        fill(ui, r, 8, hex(0xd8dad5))
    }
    if on {
        fill(
            ui,
            Rect::from_center_size(top.center_top() + vec2(0., 3.5), vec2(14., 2.)),
            1,
            ORANGE,
        )
    }
    if resp.has_focus() {
        edge(ui, r.expand(1.), 9, ALERT)
    }
    center(
        ui,
        top.translate(vec2(0., if on { 1. } else { 0. })),
        label,
        bold(if r.height() >= 39. { 15. } else { 13.5 }),
        txt,
    );
    resp
}
pub fn row(ui: &mut Ui, h: f32) -> Rect {
    ui.allocate_space(vec2(ui.available_width().max(1.), h)).1
}
pub fn section(ui: &mut Ui, s: &str) {
    let r = row(ui, 22.);
    left(
        ui,
        r.left(),
        r.center().y,
        s.to_uppercase(),
        mono(11.5),
        FAINT,
    );
}
pub fn value(ui: &mut Ui, s: &str, v: impl ToString) {
    let r = row(ui, 19.);
    left(ui, r.left(), r.center().y, s, font(13.5), MUTED);
    right(ui, r.right(), r.center().y, v, mono(13.), INK);
}
pub fn hint(ui: &mut Ui, s: impl ToString) {
    ui.label(RichText::new(s.to_string()).font(font(13.)).color(FAINT));
}
pub fn warn(ui: &mut Ui, s: impl ToString) {
    ui.label(RichText::new(s.to_string()).font(font(13.5)).color(ALERT));
}
pub fn button(ui: &mut Ui, name: &str, style: Keycap) -> bool {
    let r = row(ui, 34.);
    cap(ui, name, r, name, style).clicked()
}
pub fn choose<T: PartialEq + Copy>(ui: &mut Ui, id: &str, x: &mut T, values: &[(T, &str)]) -> bool {
    let r = row(ui, 33.);
    socket(ui, r, 9);
    let w = (r.width() - 4.) / values.len() as f32;
    let mut changed = false;
    for (i, (v, s)) in values.iter().enumerate() {
        let a = rect(
            r.left() + 2.5 + w * i as f32,
            r.top() + 2.,
            w - 1.,
            r.height() - 4.,
        );
        if cap(
            ui,
            &format!("{id}{i}"),
            a,
            s,
            if *x == *v { Keycap::On } else { Keycap::Normal },
        )
        .clicked()
        {
            *x = *v;
            changed = true
        }
    }
    changed
}
pub fn field<N: emath::Numeric>(
    ui: &mut Ui,
    name: &str,
    x: &mut N,
    range: RangeInclusive<N>,
    speed: f64,
    unit: &str,
    decimals: usize,
) -> Response {
    let r = row(ui, 29.);
    let unit_w = if unit.len() >= 5 { 60. } else { 44. };
    left(ui, r.left(), r.center().y, name, font(14.), INK);
    right(ui, r.right() - 1., r.center().y, unit, mono(11.5), FAINT);
    let input = rect(r.right() - unit_w - 78., r.top(), 78., r.height());
    fill(ui, input, 6, hex(0xcacdc7));
    fill(ui, input.shrink(1.).translate(vec2(0., 0.4)), 5, DECK);
    ui.push_id(name, |ui| {
        ui.style_mut().spacing.button_padding = vec2(5., 1.);
        ui.style_mut().spacing.interact_size = vec2(71., 24.);
        ui.visuals_mut().widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
        ui.place(
            input.shrink(1.),
            DragValue::new(x)
                .range(range)
                .speed(speed)
                .fixed_decimals(decimals)
                .update_while_editing(false),
        )
    })
    .inner
    .on_hover_text(format!("{name} · drag to adjust or click to type"))
}
pub fn toggle(ui: &mut Ui, value: &mut bool, name: &str) -> bool {
    let r = row(ui, 24.);
    let resp = ui
        .interact(r, ui.make_persistent_id(name), Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand);
    if resp.clicked() {
        *value = !*value
    }
    left(ui, r.left(), r.center().y, name, font(13.5), INK);
    let track = Rect::from_center_size(r.right_center() - vec2(18., 0.), vec2(36., 20.));
    fill(ui, track, 10, if *value { INK } else { CUT });
    let mid = track.center() + vec2(if *value { 8. } else { -8. }, 0.);
    ui.painter()
        .circle_filled(mid, 7., if *value { ORANGE } else { MILK });
    if resp.has_focus() || resp.hovered() {
        edge(ui, track.expand(1.), 11, FAINT)
    }
    resp.clicked()
}
pub fn panel(ui: &mut Ui, area: Rect, id: &str, show: impl FnOnce(&mut Ui)) {
    let mut child = ui.new_child(
        UiBuilder::new()
            .id_salt(id)
            .max_rect(area)
            .layout(Layout::top_down(Align::Min)),
    );
    child.set_clip_rect(area);
    ScrollArea::vertical()
        .id_salt(id)
        .auto_shrink([false, false])
        .show(&mut child, |ui| {
            ui.set_width((area.width() - 10.).max(100.));
            show(ui);
            ui.add_space(10.);
        });
}
