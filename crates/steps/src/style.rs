use bevy_egui::egui::*;
use std::ops::RangeInclusive;
pub const fn hex(v: u32) -> Color32 {
    Color32::from_rgb((v >> 16) as u8, (v >> 8) as u8, v as u8)
}
#[derive(Clone, Copy)]
pub struct Palette {
    pub ink: Color32,
    pub faint: Color32,
    pub muted: Color32,
    pub milk: Color32,
    pub deck: Color32,
    pub cut: Color32,
    pub blue: Color32,
    pub wash: Color32,
    pub good: Color32,
    pub alert: Color32,
    pub lip: Color32,
    pub well: Color32,
    pub cap: Color32,
    pub low: Color32,
    pub edge: Color32,
}
const GRAPHITE: Palette = Palette {
    ink: hex(0xe1e8ee),
    faint: hex(0xb3bfcb),
    muted: hex(0xc7d2de),
    milk: hex(0x202630),
    deck: hex(0x343a43),
    cut: hex(0x1c232b),
    blue: hex(0x80bcff),
    wash: hex(0x223e62),
    good: hex(0x83dbb8),
    alert: hex(0xffab91),
    lip: hex(0x555e69),
    well: hex(0x191f27),
    cap: hex(0x4b5360),
    low: hex(0x2b323a),
    edge: hex(0x10161c),
};
const PAPER: Palette = Palette {
    ink: hex(0x1c3042),
    faint: hex(0x536672),
    muted: hex(0x354e61),
    milk: hex(0xfdfefd),
    deck: hex(0xe9eeef),
    cut: hex(0xc3cfd6),
    blue: hex(0x215cbb),
    wash: hex(0xdce8fa),
    good: hex(0x13755c),
    alert: hex(0xb53711),
    lip: Color32::WHITE,
    well: hex(0xcfd5da),
    cap: hex(0xfcfcfb),
    low: hex(0xe0e5e8),
    edge: hex(0xa9b3bb),
};
pub fn palette(ui: &Ui) -> Palette {
    if ui.visuals().dark_mode {
        GRAPHITE
    } else {
        PAPER
    }
}
pub fn tone(ui: &Ui, dark: u32, light: u32) -> Color32 {
    hex(if ui.visuals().dark_mode { dark } else { light })
}
pub fn bold(s: f32) -> FontId {
    FontId::new(s, FontFamily::Name("strong".into()))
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
    ctx.set_fonts(fs);
    ctx.set_theme(Theme::Dark);
    for (theme, p) in [(Theme::Dark, GRAPHITE), (Theme::Light, PAPER)] {
        ctx.style_mut_of(theme, |s| {
            s.text_styles.insert(TextStyle::Body, font(13.));
            s.text_styles.insert(TextStyle::Button, bold(13.));
            s.text_styles.insert(TextStyle::Monospace, mono(13.));
            s.text_styles.insert(TextStyle::Heading, bold(20.));
            s.visuals.override_text_color = Some(p.ink);
            s.spacing.item_spacing = vec2(6., 5.);
            s.spacing.interact_size = vec2(40., 28.);
            s.visuals.widgets.inactive.weak_bg_fill = p.deck;
            s.visuals.widgets.inactive.bg_fill = p.milk;
            s.visuals.widgets.hovered.weak_bg_fill = p.cap;
            s.visuals.widgets.active.weak_bg_fill = p.low;
            s.visuals.widgets.active.bg_fill = p.well;
            s.visuals.widgets.active.bg_stroke = Stroke::new(1., p.faint);
            s.visuals.widgets.active.fg_stroke = Stroke::new(1., p.ink);
            s.visuals.selection.bg_fill = p.well;
            s.visuals.selection.stroke = Stroke::new(1., p.ink);
            s.visuals.hyperlink_color = p.blue;
            s.visuals.extreme_bg_color = p.milk;
            s.visuals.panel_fill = p.deck;
            s.visuals.window_fill = p.deck;
        })
    }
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
fn motor_pixels(side: u32) -> ColorImage {
    let mut source = image::load_from_memory_with_format(
        include_bytes!("../../../assets/brand/motor.png"),
        image::ImageFormat::Png,
    )
    .expect("bundled motor icon")
    .into_rgba8();
    // Filter premultiplied channels so transparent pixels cannot tint the rim.
    for pixel in source.pixels_mut() {
        let alpha = u16::from(pixel[3]);
        for channel in &mut pixel.0[..3] {
            *channel = ((u16::from(*channel) * alpha + 127) / 255) as u8;
        }
    }
    let scaled =
        image::imageops::resize(&source, side, side, image::imageops::FilterType::Lanczos3);
    ColorImage::from_rgba_premultiplied([side as usize; 2], scaled.as_raw())
}

pub fn motor_logo(ui: &Ui, r: Rect) {
    let ctx = ui.ctx();
    let scale = ctx.pixels_per_point();
    let side = (r.width() * scale).round().max(1.) as u32;
    let key = Id::new(("steps motor logo", side));
    let texture = ctx
        .data(|d| d.get_temp::<TextureHandle>(key))
        .unwrap_or_else(|| {
            let t = ctx.load_texture("steps motor", motor_pixels(side), TextureOptions::NEAREST);
            ctx.data_mut(|d| d.insert_temp(key, t.clone()));
            t
        });
    // Align the quad with the physical pixel grid, including fractional UI scales.
    let top_left = pos2(
        (r.min.x * scale).round() / scale,
        (r.min.y * scale).round() / scale,
    );
    let bounds = Rect::from_min_size(top_left, Vec2::splat(side as f32 / scale));
    ui.painter()
        .image(texture.id(), bounds, rect(0., 0., 1., 1.), Color32::WHITE);
}

// Tiled monochrome finish. Make the texture once per egui context.
fn grain(ctx: &Context) -> TextureHandle {
    let key = Id::new("panel grain");
    if let Some(t) = ctx.data(|d| d.get_temp::<TextureHandle>(key)) {
        return t;
    }
    let mut seed = 17u32;
    let pixels = (0..128 * 128)
        .map(|_| {
            seed = seed.wrapping_mul(1664525).wrapping_add(1013904223);
            Color32::from_gray((seed >> 24) as u8)
        })
        .collect();
    let t = ctx.load_texture(
        "panel grain",
        ColorImage::new([128, 128], pixels),
        TextureOptions::LINEAR_REPEAT,
    );
    ctx.data_mut(|d| d.insert_temp(key, t.clone()));
    t
}
pub fn gradient(ui: &Ui, r: Rect, a: Color32, b: Color32) {
    let mut mesh = Mesh::default();
    for p in [r.left_top(), r.right_top()] {
        mesh.colored_vertex(p, a)
    }
    for p in [r.right_bottom(), r.left_bottom()] {
        mesh.colored_vertex(p, b)
    }
    mesh.add_triangle(0, 1, 2);
    mesh.add_triangle(2, 3, 0);
    ui.painter().add(mesh);
}
pub fn shell(ui: &Ui, r: Rect, top: bool) {
    let p = palette(ui);
    gradient(
        ui,
        r,
        if top {
            tone(ui, 0x414852, 0xf7f8f8)
        } else {
            tone(ui, 0x373e47, 0xf1f3f5)
        },
        if top {
            p.deck
        } else {
            tone(ui, 0x2e353e, 0xe5eaec)
        },
    );
    ui.painter().image(
        grain(ui.ctx()).id(),
        r,
        Rect::from_min_size(Pos2::ZERO, r.size() / 100.),
        Color32::from_white_alpha(5),
    );
    line(ui, r.left_top(), r.right_top(), p.lip);
    line(
        ui,
        r.left_bottom() - vec2(0., 0.5),
        r.right_bottom() - vec2(0., 0.5),
        p.cut,
    );
}
pub fn inset(ui: &Ui, r: Rect) {
    let p = palette(ui);
    fill(ui, r.translate(vec2(0., 1.)), 6, p.lip);
    fill(ui, r, 6, p.edge);
    fill(ui, r.shrink(1.).translate(vec2(0., 0.6)), 5, p.milk);
}
pub fn seat(ui: &Ui, r: Rect) {
    let p = palette(ui);
    fill(ui, r.translate(vec2(0., 1.)), 8, p.lip);
    fill(ui, r, 8, p.edge);
    fill(ui, r.shrink(1.).translate(vec2(0., 0.5)), 7, p.well);
}
pub fn pressed(ui: &Ui, r: Rect, hover: bool) {
    fill(ui, r.translate(vec2(0., 1.)), 6, palette(ui).lip);
    fill(ui, r, 6, tone(ui, 0x0c1015, 0x20262c));
    fill(
        ui,
        r.shrink(1.).translate(vec2(0., 0.7)),
        5,
        if hover {
            tone(ui, 0x272c32, 0x444a50)
        } else {
            tone(ui, 0x191e24, 0x30353a)
        },
    );
    line(
        ui,
        r.left_top() + vec2(5., 1.),
        r.right_top() + vec2(-5., 1.),
        Color32::from_black_alpha(84),
    );
}
pub fn raised(ui: &Ui, r: Rect, hover: bool) {
    let p = palette(ui);
    face(
        ui,
        r,
        if hover {
            tone(ui, 0x586270, 0xffffff)
        } else {
            p.cap
        },
        if hover {
            tone(ui, 0x444c58, 0xf7f9fb)
        } else {
            tone(ui, 0x3b424c, 0xebedef)
        },
        p.edge,
    );
}
pub fn face(ui: &Ui, r: Rect, a: Color32, b: Color32, rim: Color32) {
    fill(
        ui,
        r.translate(vec2(0., 1.8)).expand(0.7),
        7,
        Color32::from_black_alpha(24),
    );
    fill(
        ui,
        r.translate(vec2(0., 1.)),
        6,
        Color32::from_black_alpha(60),
    );
    fill(ui, r, 6, rim);
    let inner = r.shrink(1.);
    fill(ui, inner, 5, b);
    fill(
        ui,
        Rect::from_min_max(inner.min, pos2(inner.right(), inner.center().y + 2.)),
        5,
        a,
    );
    gradient(
        ui,
        Rect::from_min_max(inner.min + vec2(0., 5.), inner.max - vec2(0., 5.)),
        a,
        b,
    );
    line(
        ui,
        inner.left_top() + vec2(4., 0.),
        inner.right_top() - vec2(4., 0.),
        Color32::from_white_alpha(45),
    );
}
#[derive(Clone, Copy, PartialEq)]
pub enum Keycap {
    Normal,
    On,
    Action,
    Quiet,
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
    let hover = resp.hovered();
    let txt = match style {
        Keycap::On => {
            pressed(ui, r, hover && !down);
            Color32::WHITE
        }
        Keycap::Action => {
            if down {
                fill(ui, r, 6, hex(0x1e4d92))
            } else {
                face(
                    ui,
                    r,
                    if hover { hex(0x4986e2) } else { hex(0x3d75cc) },
                    hex(0x215db9),
                    hex(0x154583),
                )
            }
            Color32::WHITE
        }
        Keycap::Disabled => palette(ui).faint,
        _ => {
            if down {
                seat(ui, r)
            } else if style == Keycap::Normal {
                raised(ui, r, hover)
            } else if hover {
                fill(ui, r, 4, palette(ui).cap)
            }
            palette(ui).ink
        }
    };
    if resp.has_focus() {
        edge(ui, r.expand(1.), 6, palette(ui).faint)
    }
    if !label.is_empty() {
        center(
            ui,
            r.translate(vec2(0., if down { 1. } else { 0. })),
            label,
            if matches!(style, Keycap::On | Keycap::Action) {
                bold(12.5)
            } else {
                font(12.5)
            },
            txt,
        )
    }
    resp
}
pub fn row(ui: &mut Ui, h: f32) -> Rect {
    ui.allocate_space(vec2(ui.available_width().max(1.), h)).1
}
pub fn chevron(ui: &Ui, c: Pos2) {
    ui.painter().add(Shape::line(
        vec![c + vec2(-4., -2.), c + vec2(0., 2.), c + vec2(4., -2.)],
        Stroke::new(1.4, palette(ui).faint),
    ));
}
pub fn section(ui: &mut Ui, s: &str) {
    let r = row(ui, 22.);
    left(
        ui,
        r.left(),
        r.center().y,
        s.to_uppercase(),
        mono(11.),
        palette(ui).faint,
    );
}
pub fn value(ui: &mut Ui, s: &str, v: impl ToString) {
    let r = row(ui, 19.);
    left(ui, r.left(), r.center().y, s, font(13.5), palette(ui).muted);
    right(ui, r.right(), r.center().y, v, mono(13.), palette(ui).ink);
}
pub fn hint(ui: &mut Ui, s: impl ToString) {
    ui.label(
        RichText::new(s.to_string())
            .font(font(13.))
            .color(palette(ui).faint),
    );
}
pub fn warn(ui: &mut Ui, s: impl ToString) {
    ui.label(
        RichText::new(s.to_string())
            .font(font(13.5))
            .color(palette(ui).alert),
    );
}
pub fn button(ui: &mut Ui, name: &str, style: Keycap) -> bool {
    let r = row(ui, 34.);
    cap(ui, name, r, name, style).clicked()
}
pub fn choose<T: PartialEq + Copy>(ui: &mut Ui, id: &str, x: &mut T, values: &[(T, &str)]) -> bool {
    let r = row(ui, 33.);
    seat(ui, r);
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
            if *x == *v { Keycap::On } else { Keycap::Quiet },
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
    let r = row(ui, 30.);
    let unit_w = if unit.len() >= 5 { 55. } else { 36. };
    let input = rect(r.right() - unit_w - 62., r.top(), 62. + unit_w, r.height());
    left(ui, r.left(), r.center().y, name, font(13.), palette(ui).ink);
    inset(ui, input);
    right(
        ui,
        input.right() - 8.,
        r.center().y,
        unit,
        mono(11.),
        palette(ui).faint,
    );
    let mut child = ui.new_child(UiBuilder::new().id_salt(name).max_rect(input.shrink(2.)));
    child.style_mut().spacing.button_padding = vec2(1., 1.);
    child.style_mut().spacing.interact_size = vec2(55., 24.);
    child.visuals_mut().widgets.inactive.weak_bg_fill = Color32::TRANSPARENT;
    let resp = child.place(
        rect(input.left() + 2., input.top() + 2., 58., 26.),
        DragValue::new(x)
            .range(range)
            .speed(speed)
            .max_decimals(decimals)
            .custom_formatter(move |v, _| {
                let n = format!("{v:.decimals$}");
                if decimals == 0 {
                    n
                } else {
                    n.trim_end_matches('0').trim_end_matches('.').to_string()
                }
            })
            .update_while_editing(false),
    );
    if resp.has_focus() || resp.hovered() || resp.dragged() {
        edge(ui, input, 5, palette(ui).faint)
    }
    resp.on_hover_text(format!("{name} · drag to adjust or click to type"))
}
pub fn toggle(ui: &mut Ui, value: &mut bool, name: &str) -> bool {
    let r = row(ui, 24.);
    let resp = ui
        .interact(r, ui.make_persistent_id(name), Sense::click())
        .on_hover_cursor(CursorIcon::PointingHand);
    if resp.clicked() {
        *value = !*value
    }
    left(
        ui,
        r.left(),
        r.center().y,
        name,
        font(13.5),
        palette(ui).ink,
    );
    let track = Rect::from_center_size(r.right_center() - vec2(18., 0.), vec2(36., 20.));
    fill(ui, track.translate(vec2(0., 1.)), 10, palette(ui).lip);
    fill(
        ui,
        track,
        10,
        if *value {
            tone(ui, 0x737e89, 0x42484f)
        } else {
            palette(ui).well
        },
    );
    let mid = track.center() + vec2(if *value { 8. } else { -8. }, 0.);
    ui.painter()
        .circle_filled(mid + vec2(0., 1.), 7.5, Color32::from_black_alpha(70));
    ui.painter().circle_filled(mid, 7., Color32::WHITE);
    if resp.has_focus() || resp.hovered() {
        edge(ui, track.expand(1.), 11, palette(ui).faint)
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
    child.set_clip_rect(ui.clip_rect().intersect(area));
    ScrollArea::vertical()
        .id_salt(id)
        .auto_shrink([false, false])
        .show(&mut child, |ui| {
            ui.set_width((area.width() - 10.).max(100.));
            show(ui);
            ui.add_space(3.);
        });
}
