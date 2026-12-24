//! The Bevy scene owns rendering, picking, view transforms and kinematic playback.
use super::{bench::*, mesh::*};
use bevy::{
    camera::ScalingMode, core_pipeline::tonemapping::Tonemapping,
    light::CascadeShadowConfigBuilder, prelude::*,
};
use std::f64::consts::{PI, TAU};
use steps_core::{Assembly, Design, Driver, Family, Group, Project, cycloid, involute};

#[derive(Clone, Copy, Debug, PartialEq)]
enum Joint {
    Fixed,
    Shaft,
    Output,
    Planet(u32),
    Disc,
    Eccentric,
}
#[derive(Component)]
pub struct Body {
    g: Group,
    j: Joint,
    rest: Transform,
    offset: f32,
    surface: Surface,
    layer: i8,
}
/// Display-only witness mark on the first pole, never a manufactured part.
#[derive(Component)]
pub struct PoleIndex;

// Keep the source handle on Body so changing the plane never clips a previous cut.
#[derive(Component, Default)]
pub struct Section {
    plane: Option<(Vec3, f32)>,
    empty: bool,
    cut_color: [f32; 4],
}

pub fn studio(mut cmds: Commands) {
    cmds.insert_resource(ClearColor(Color::srgb_u8(25, 33, 43)));
    cmds.insert_resource(GlobalAmbientLight {
        brightness: 335.,
        color: Color::srgb(0.98, 0.99, 1.),
        ..default()
    });
    cmds.spawn((
        Camera3d::default(),
        Projection::Orthographic(OrthographicProjection {
            scaling_mode: ScalingMode::FixedVertical {
                viewport_height: 0.19,
            },
            far: 3.,
            near: 0.005,
            ..OrthographicProjection::default_3d()
        }),
        Tonemapping::Linear,
        Msaa::Off,
        bevy::anti_alias::fxaa::Fxaa::default(),
        #[cfg(not(target_arch = "wasm32"))] // SSAO requires compute shaders.
        bevy::pbr::ScreenSpaceAmbientOcclusion {
            radius: 0.011,
            constant_object_thickness: 0.003,
            ..default()
        },
        Transform::from_xyz(0.2, 0.16, 0.32).looking_at(Vec3::ZERO, Vec3::Y),
    ));
    for (k, dir, intensity, rgb) in [
        (0, Vec3::new(-2.2, 3.2, 3.7), 2650., [1., 0.97, 0.91]),
        (1, Vec3::new(3., 1.7, 0.8), 1230., [0.84, 0.91, 1.]),
        (2, Vec3::new(1., 2., -3.), 3850., [1., 1., 1.]),
        (3, Vec3::new(-0.8, -3., -1.2), 630., [1., 0.93, 0.87]),
    ] {
        // WebGL 2 supports a single directional light. Match the fill lights'
        // illuminance at the center of the assembly with distant point sources.
        #[cfg(target_arch = "wasm32")]
        if k != 0 {
            let distance = 0.65;
            cmds.spawn((
                PointLight {
                    color: Color::srgb(rgb[0], rgb[1], rgb[2]),
                    intensity: intensity * 4.0 * std::f32::consts::PI * distance * distance,
                    range: 2.,
                    radius: 0.02,
                    shadow_maps_enabled: false,
                    ..default()
                },
                Transform::from_translation(dir.normalize() * distance),
            ));
            continue;
        }
        let cascades: bevy::light::CascadeShadowConfig = CascadeShadowConfigBuilder {
            num_cascades: 1,
            minimum_distance: 0.005,
            maximum_distance: 0.68,
            ..default()
        }
        .into();
        cmds.spawn((
            DirectionalLight {
                color: Color::srgb(rgb[0], rgb[1], rgb[2]),
                illuminance: intensity,
                shadow_maps_enabled: k == 0,
                shadow_depth_bias: 0.003,
                shadow_normal_bias: 0.4,
                ..default()
            },
            cascades,
            Transform::from_translation(dir).looking_at(Vec3::ZERO, Vec3::Y),
        ));
    }
}
pub fn camera(b: Res<Bench>, mut cam: Single<(&mut Transform, &mut Projection), With<Camera3d>>) {
    let (tr, projection) = &mut *cam;
    let rotation = Quat::from_rotation_y(b.yaw) * Quat::from_rotation_x(-b.pitch);
    **tr = Transform::from_translation(rotation * (Vec3::Z * 0.4)).with_rotation(rotation);
    if let Projection::Orthographic(q) = &mut **projection {
        q.viewport_origin = b.origin;
        q.scaling_mode = ScalingMode::FixedVertical {
            viewport_height: b.span / b.zoom,
        };
    }
}
pub fn pick(
    mut b: ResMut<Bench>,
    mut cast: MeshRayCast,
    view: Single<(&Camera, &GlobalTransform), With<Camera3d>>,
    bodies: Query<&Body>,
) {
    if let Some(at) = b.pick.take()
        && let Ok(ray) = view.0.viewport_to_world(view.1, at)
    {
        if let Some((entity, _)) = cast.cast_ray(ray, &MeshRayCastSettings::default()).first()
            && let Ok(part) = bodies.get(*entity)
        {
            b.select(part.g)
        } else {
            b.selected = None
        }
    }
}
type MovingBody<'a> = (
    &'a Body,
    &'a mut Transform,
    &'a mut Visibility,
    &'a mut MeshMaterial3d<StandardMaterial>,
    Has<PoleIndex>,
);
pub fn sync(b: Res<Bench>, mut bodies: Query<MovingBody>) {
    let d = b.p.design;
    let g = &b.a.gear;
    for (body, mut tr, mut v, mut mat, index) in &mut bodies {
        let show = if index && (b.view != View::Cutaway || b.isolated.is_some()) {
            false
        } else if let Some(iso) = b.isolated {
            iso == body.g
        } else {
            !b.hidden.contains(&body.g)
                && match b.view {
                    View::Plan => false,
                    View::Internal => body.layer < 3,
                    View::Motor => body.layer <= 0,
                    View::Exploded | View::Assembled | View::Cutaway => true,
                }
        };
        let visible = if show {
            Visibility::Visible
        } else {
            Visibility::Hidden
        };
        if *v != visible {
            *v = visible
        }
        if !show {
            continue;
        }
        let handle = if b.selected == Some(body.g) {
            &body.surface.active
        } else {
            &body.surface.basic
        };
        if mat.0 != *handle {
            mat.0 = handle.clone()
        }
        let t = b.angle;
        let (x, y, theta) = match body.j {
            Joint::Fixed => (0., 0., 0.),
            Joint::Shaft => (0., 0., t),
            Joint::Output => (0., 0., g.output(t)),
            Joint::Planet(i) => {
                let p = g.pose(&d, t, i);
                (p.x, p.y, p.angle)
            }
            Joint::Disc | Joint::Eccentric => {
                let p = g.pose(&d, t, 0);
                (
                    p.x,
                    p.y,
                    if body.j == Joint::Eccentric {
                        t
                    } else {
                        p.angle
                    },
                )
            }
        };
        let q = Quat::from_rotation_z(theta.rem_euclid(TAU) as f32);
        let off = if b.view == View::Exploded {
            b.separation * MAX_SPREAD * body.offset
        } else {
            0.
        };
        let pos = q * body.rest.translation + Vec3::new(x as f32, y as f32, off) * 0.001;
        let new = Transform {
            translation: pos,
            rotation: q * body.rest.rotation,
            ..body.rest
        };
        // Only omit hardware attached to the removed housing. The magnets
        // stay on the moving shaft, including on the exposed side of the bell.
        if b.view == View::Cutaway
            && b.isolated.is_none()
            && body.g == Group::Fixing
            && body.layer > 0
            && new.translation.x > section_x(&b)
        {
            *v = Visibility::Hidden;
        }
        if *tr != new {
            *tr = new
        }
    }
}
pub const MAX_SPREAD: f32 = 1.8;

fn section_x(b: &Bench) -> f32 {
    (0.5 - b.cut_depth) * b.a.diameter as f32 * 0.001
}

/// The cut stays attached to the housing while the shaft and carrier turn.
/// Mesh3d is shared by the renderer, the shadow pass and the picking system.
pub fn section_meshes(
    b: Res<Bench>,
    mut assets: ResMut<Assets<Mesh>>,
    mut query: Query<(
        &Body,
        &Transform,
        &mut Mesh3d,
        &mut Section,
        &mut Visibility,
    )>,
) {
    for (body, tr, mut mesh, mut section, mut visibility) in &mut query {
        let plane = (b.view == View::Cutaway && b.isolated.is_none()).then(|| {
            (
                tr.rotation.inverse() * Vec3::X,
                section_x(&b) - tr.translation.x,
            )
        });
        if section.plane != plane {
            section.empty = false;
            mesh.0 = body.surface.mesh.clone();
            if let Some((normal, distance)) = plane {
                let source = assets.get(&body.surface.mesh).expect("generated solid");
                let clipped = section::clip(source, normal, distance, section.cut_color);
                section.empty = clipped.count_vertices() == 0;
                if !section.empty {
                    mesh.0 = assets.add(clipped);
                }
            }
            section.plane = plane;
        }
        if section.empty {
            *visibility = Visibility::Hidden;
        }
    }
}
struct Build<'a, 'w, 's> {
    cmds: &'a mut Commands<'w, 's>,
    meshes: &'a mut Assets<Mesh>,
    mats: &'a mut Assets<StandardMaterial>,
    stock: &'a Stock,
    center: f64,
    layer: i8,
    offset: f32,
}
fn pos(x: f64, y: f64, z: f64, angle: f64) -> Transform {
    Transform::from_xyz(x as f32 * 0.001, y as f32 * 0.001, z as f32 * 0.001)
        .with_rotation(Quat::from_rotation_z(angle as f32))
}
fn z(v: f64) -> Transform {
    pos(0., 0., v, 0.)
}
fn polar(rad: f64, t: f64, v: f64) -> Transform {
    pos(rad * t.cos(), rad * t.sin(), v, t)
}
fn angles(n: u32) -> impl Iterator<Item = f64> {
    (0..n).map(move |i| TAU * i as f64 / n as f64)
}
const AL: u32 = 0xb8bcc0;
const IRON: u32 = 0x60646b;
const GUN: u32 = 0x373b40;
const DARK: u32 = 0x24272a;
const ORANGE: u32 = 0xff5825;
impl Build<'_, '_, '_> {
    fn plane(&mut self, layer: i8, offset: f32) {
        self.layer = layer;
        self.offset = offset
    }
    fn finish(&mut self, s: Solid, color: u32) -> Surface {
        let (metal, rough) = match color {
            ORANGE => (0.16, 0.28),
            GUN | DARK => (0.47, 0.32),
            AL => (0.62, 0.27),
            _ => (0.52, 0.32),
        };
        Surface::new(
            s.build(),
            material(color, metal, rough),
            self.meshes,
            self.mats,
        )
    }
    fn mount(&mut self, s: &Surface, g: Group, j: Joint, mut rest: Transform) -> Entity {
        rest.translation.z -= self.center as f32 * 0.001;
        self.cmds
            .spawn((
                Name::new(format!("{g:?} / {j:?}")),
                Mesh3d(s.mesh.clone()),
                MeshMaterial3d(s.basic.clone()),
                rest,
                Body {
                    g,
                    j,
                    rest,
                    offset: self.offset,
                    surface: s.clone(),
                    layer: self.layer,
                },
            ))
            .id()
    }
    fn stock(&mut self, id: &str, g: Group, j: Joint, tr: Transform) {
        let stock = self.stock;
        for s in &stock.0[id] {
            self.mount(s, g, j, tr);
        }
    }
    fn add(&mut self, g: Group, j: Joint, s: Solid, color: u32, tr: Transform) {
        let m = self.finish(s, color);
        self.mount(&m, g, j, tr);
    }
    fn sectioned(&mut self, g: Group, j: Joint, s: Solid, color: u32, tr: Transform) {
        let m = self.finish(s, color);
        let id = self.mount(&m, g, j, tr);
        // Keep the factory coating on the outside and show bright stock at the cut.
        let base = self.mats.get(&m.basic).unwrap().base_color.to_linear();
        let gain = |channel: f32| 0.69 / channel.max(0.012);
        self.cmds.entity(id).insert(Section {
            cut_color: [gain(base.red), gain(base.green), gain(base.blue), 1.],
            ..default()
        });
    }
    fn make(&mut self, p: &Project, a: &Assembly) {
        use Group::*;
        let d = p.design;
        let g = &a.gear;
        let m = &a.motor;
        let r = a.diameter / 2.;
        let ir = a.inner * 0.5;
        let l = d.stack_mm();
        let mid = a.stack_z + l / 2.;
        let gz = a.gear_z + g.width / 2.;
        let bolt = r - 3.1;
        self.plane(-1, -108.);
        let board_z = a.back - 11.8;
        let b = a.board;
        match d.driver {
            Driver::Custom => {
                let (x, y) = (b.width / 2., b.length / 2.);
                let holes = ([-0.5, 0.5])
                    .into_iter()
                    .flat_map(|i| {
                        [-0.5, 0.5].map(move |j| at(1.6, i * b.pattern[0], j * b.pattern[1], 24))
                    })
                    .collect();
                self.add(
                    Board,
                    Joint::Fixed,
                    plate(vec![[-x, -y], [x, -y], [x, y], [-x, y]], holes, 1.6),
                    0x195245,
                    z(board_z),
                );
                self.add(
                    Board,
                    Joint::Fixed,
                    plate(vec![[-3., -3.], [3., -3.], [3., 3.], [-3., 3.]], vec![], 1.),
                    DARK,
                    z(board_z + 1.3),
                );
                self.add(
                    Board,
                    Joint::Fixed,
                    plate(
                        vec![
                            [-5., -4. - b.connector],
                            [5., -4. - b.connector],
                            [5., 4.],
                            [-5., 4.],
                        ],
                        vec![],
                        (b.height - 2.6).max(0.1),
                    ),
                    DARK,
                    pos(0., -y + 4., board_z - b.height * 0.5 + 0.5, 0.),
                )
            }
            Driver::N1 => self.stock("n1", Board, Joint::Fixed, z(board_z)),
            Driver::R4 => self.stock("r4", Board, Joint::Fixed, z(board_z)),
        }
        if !d.external {
            for i in [-0.5, 0.5] {
                for j in [-0.5, 0.5] {
                    let (x, y) = (i * b.pattern[0], j * b.pattern[1]);
                    self.stock("spacer", Fixing, Joint::Fixed, pos(x, y, board_z + 4.8, 0.));
                    self.stock(
                        "m3",
                        Fixing,
                        Joint::Fixed,
                        pos(x, y, board_z - 0.8, 0.)
                            .with_rotation(Quat::from_rotation_x(std::f32::consts::PI)),
                    );
                }
            }
        }
        self.plane(-1, -88.);
        self.stock("sense", Board, Joint::Shaft, z(board_z + 4.25));
        let capholes = || {
            let mut h = pattern(6, bolt, 1.65, PI / 6.);
            h.push(circle(8.));
            h
        };
        self.sectioned(
            Housing,
            Joint::Fixed,
            plate(circle(r), capholes(), 3.),
            GUN,
            z(a.back - 1.5),
        );
        self.sectioned(
            Housing,
            Joint::Fixed,
            ring(8., m.root - m.yoke, l + 2. * m.lead + 3., 0.3),
            AL,
            z(mid - 2.5),
        );
        self.plane(1, -73.);
        let body_h = a.gear_z - a.back;
        self.sectioned(
            Housing,
            Joint::Fixed,
            ring(ir, r - 3., body_h - 6., 0.4),
            GUN,
            z(a.back + body_h / 2. + 3.),
        );
        let mut land_holes = pattern(6, bolt, 1.25, PI / 6.);
        land_holes.push(circle(ir));
        self.sectioned(
            Housing,
            Joint::Fixed,
            plate(circle(r), land_holes, 6.),
            GUN,
            z(a.back + 3.),
        );
        for (k, at) in [7., 8.2, 9.4, body_h - 2., body_h - 3.2, body_h - 4.4]
            .into_iter()
            .enumerate()
        {
            self.sectioned(
                Housing,
                Joint::Fixed,
                ring(r - 3.2, r - 2.985, 0.42, 0.035),
                if k == 3 { ORANGE } else { DARK },
                z(a.back + at),
            );
        }
        self.plane(-1, -27.);
        for v in [a.back + 3., mid + l / 2. - 2.] {
            self.stock("688", Bearing, Joint::Shaft, z(v))
        }
        self.plane(-1, -28.);
        let length = a.gear_z + g.width - (board_z + 5.5);
        self.add(
            Shaft,
            Joint::Shaft,
            ring(0.1, 4., length, 0.22),
            AL,
            z(a.gear_z + g.width - length / 2.),
        );
        self.add(
            Shaft,
            Joint::Shaft,
            ring(0.1, 1.9, 0.15, 0.04),
            DARK,
            z(a.gear_z + g.width + 0.075),
        );
        self.plane(0, -29.);
        self.add(
            Stator,
            Joint::Fixed,
            ring(m.root - m.yoke, m.root, l, 0.2),
            IRON,
            z(mid),
        );
        let a0 = PI / d.slots as f64 * 0.91;
        let x = m.root - 0.22;
        let y = m.tooth / 2.;
        let tip = d.radius - 1.25;
        let mut outline = vec![[x, -y], [tip, -y], [tip * a0.cos(), -tip * a0.sin()]];
        for i in 0..=10 {
            let t = a0 * (i as f64 / 5. - 1.);
            outline.push([d.radius * t.cos(), d.radius * t.sin()])
        }
        outline.extend([[tip * a0.cos(), tip * a0.sin()], [tip, y], [x, y]]);
        let teeth = self.finish(plate(outline, vec![], l), IRON);
        let mut coil = Solid::default();
        let wire_r = (d.wire() + 0.04) / 2.;
        steps_core::wire_routes(&d, m.root, m.tooth, |xp, w| {
            let end = l / 2. + w - y;
            coil.coil(xp, w, -end, end, wire_r, w - y)
        });
        let copper = self.finish(coil, 0xd36b32);
        for t in angles(d.slots) {
            self.mount(&teeth, Stator, Joint::Fixed, pos(0., 0., mid, t));
            self.mount(&copper, Winding, Joint::Fixed, pos(0., 0., mid, t));
        }
        self.plane(0, 1.);
        let ro = m.rotor_od * 0.5;
        self.sectioned(
            Rotor,
            Joint::Shaft,
            ring(ro - 2.25, ro, l + 2. * m.lead + 1., 0.24),
            GUN,
            z(mid),
        );
        for t in angles(d.poles) {
            let r = d.radius + d.gap + 1.;
            for k in 0..d.stack / 20 {
                self.stock(
                    "m20",
                    Magnet,
                    Joint::Shaft,
                    polar(r, t, a.stack_z + 10. + k as f64 * 20.),
                )
            }
            if !d.stack.is_multiple_of(20) {
                self.stock("m10", Magnet, Joint::Shaft, polar(r, t, a.stack_z + l - 5.))
            }
        }
        // A single dot makes shaft motion legible even when the camera samples
        // almost exactly one pole pitch per frame. Keep it on the first tile.
        let mark = self.finish(plate(at(1.25, 0., 0., 32), vec![], 0.02), 0x17202a);
        let tr = pos(d.radius + d.gap + 2.025, 0., a.stack_z + 4., 0.)
            .with_rotation(Quat::from_rotation_y(std::f32::consts::FRAC_PI_2));
        let index = self.mount(&mark, Magnet, Joint::Shaft, tr);
        self.cmds.entity(index).insert(PoleIndex);
        self.plane(1, 9.);
        let mut holes = pattern(12, ro * 0.68, ro * 0.142, 0.);
        holes.push(circle(4.));
        self.sectioned(
            Rotor,
            Joint::Shaft,
            plate(circle(ro), holes, 2.5),
            DARK,
            z(mid + l / 2. + m.lead + 1.75),
        );
        self.plane(1, 25.);
        let collar = a.cover_z - a.gear_z;
        let mut land = pattern(6, bolt, 1.25, PI / 6.);
        land.push(circle(g.outer / 2.));
        self.sectioned(
            Housing,
            Joint::Fixed,
            plate(circle(r), land, collar),
            GUN,
            z(a.gear_z + collar / 2.),
        );
        self.plane(2, 25.);
        match d.family {
            Family::Planetary => {
                if d.stock(&p.conditions) {
                    self.stock("sun20", Input, Joint::Shaft, z(gz))
                } else {
                    self.add(
                        Input,
                        Joint::Shaft,
                        plate(
                            involute(d.sun, d.module_mm, d.backlash, false),
                            vec![circle(4.)],
                            g.width,
                        ),
                        0xc9a269,
                        z(gz),
                    )
                }
                let ratio_offset = if !d.planet.is_multiple_of(2) {
                    PI / g.ring_teeth as f64
                } else {
                    0.
                };
                self.sectioned(
                    Ring,
                    Joint::Fixed,
                    plate(
                        circle(g.outer / 2.),
                        vec![involute(g.ring_teeth, d.module_mm, d.backlash, true)],
                        g.width,
                    ),
                    AL,
                    pos(0., 0., gz, ratio_offset),
                );
                let rp = d.planet as f64 * d.module_mm * 0.5;
                let grooves = if rp > 16. {
                    Some(self.finish(ring(rp - 2.6, rp - 2.35, 0.03, 0.), IRON))
                } else {
                    None
                };
                let wheel = self.finish(
                    plate(
                        involute(d.planet, d.module_mm, d.backlash, false),
                        vec![circle(11.)],
                        g.width,
                    ),
                    0xb4b8ba,
                );
                for i in 0..d.planets {
                    self.mount(&wheel, Stage, Joint::Planet(i), z(gz));
                    if let Some(ref lathe) = grooves {
                        self.mount(
                            lathe,
                            Stage,
                            Joint::Planet(i),
                            z(gz + g.width * 0.5 + 0.012),
                        );
                    }
                    self.stock(
                        "608",
                        Bearing,
                        Joint::Planet(i),
                        z(gz + (g.width - 7.) / 2.),
                    )
                }
            }
            Family::Cycloidal => {
                let mut holes = pattern(g.count, g.output_pitch, 4. + d.eccentric + d.relief, 0.);
                holes.push(circle(16.));
                self.add(
                    Stage,
                    Joint::Disc,
                    plate(cycloid(&d, 512), holes, g.width),
                    AL,
                    z(gz),
                );
                self.add(
                    Input,
                    Joint::Eccentric,
                    plate(circle(7.5), vec![at(4., -d.eccentric, 0., 64)], g.width),
                    0xc9a269,
                    z(gz),
                );
                self.stock("6002", Bearing, Joint::Eccentric, z(gz));
                // Remove the axial retainer with the cover to reveal the full lobe contour.
                self.plane(3, 43.);
                self.sectioned(
                    Ring,
                    Joint::Fixed,
                    plate(
                        circle(g.outer / 2.),
                        {
                            let mut h = pattern(g.ring_teeth, g.pitch, 2., 0.);
                            h.push(circle(g.pitch - 2.55));
                            h
                        },
                        5.75,
                    ),
                    DARK,
                    z(gz + g.width / 2. + 3.125),
                );
                self.plane(2, 25.);
                for t in angles(g.ring_teeth) {
                    self.stock("d4", Ring, Joint::Fixed, polar(g.pitch, t, a.gear_z + 7.5))
                }
            }
        }
        self.plane(2, 35.);
        for t in angles(g.count) {
            self.stock(
                "d8",
                Stage,
                Joint::Output,
                polar(g.output_pitch, t, a.carrier_z - 2.5),
            )
        }
        self.plane(3, 54.);
        let mut h = pattern(g.count, g.output_pitch, 4., 0.);
        h.extend(pattern(
            g.count,
            g.output_pitch * 0.8,
            if g.count == 3 { 6.0 } else { 3.5 },
            PI / g.count as f64,
        ));
        h.push(circle(5.));
        self.sectioned(
            Carrier,
            Joint::Output,
            plate(circle(g.output_pitch + 5.), h, 4.),
            AL,
            z(a.carrier_z + 2.),
        );
        self.sectioned(
            Carrier,
            Joint::Output,
            ring(5., d.bore() / 2., a.depth - a.carrier_z - 6.4, 0.25),
            GUN,
            z((a.depth + a.carrier_z + 1.6) / 2.),
        );
        self.plane(3, 96.);
        self.stock(
            if d.large_bearing { "6806" } else { "6805" },
            Bearing,
            Joint::Output,
            z(a.cover_z + 3.5),
        );
        if !d.large_bearing {
            self.stock("clip", Bearing, Joint::Output, z(a.cover_z + 7.8))
        }
        self.plane(3, 84.);
        let mut holes = pattern(6, bolt, 1.65, PI / 6.);
        holes.push(circle(d.bore() / 2. + 6.));
        self.sectioned(
            Housing,
            Joint::Fixed,
            plate(circle(r), holes, 4.),
            GUN,
            z(a.cover_z + 2.),
        );
        let mut pockets = pattern(6, bolt, 2.85, PI / 6.);
        pockets.push(circle(d.bore() / 2. + 6.));
        self.sectioned(
            Housing,
            Joint::Fixed,
            plate(circle(r), pockets, 3.),
            GUN,
            z(a.cover_z + 5.5),
        );
        for (r0, col) in [(r - 7., IRON), (d.bore() / 2. + 7.4, DARK), (r - 8., DARK)] {
            self.sectioned(
                Housing,
                Joint::Fixed,
                ring(r0, r0 + 0.42, 0.14, 0.04),
                col,
                z(a.cover_z + 7.05),
            );
        }
        self.plane(3, 105.);
        let mut flange = pattern(6, d.bore() / 2. - 2., 1.35, 0.);
        flange.push(circle(5.));
        self.add(
            Carrier,
            Joint::Output,
            plate(circle(d.bore() / 2. + 2.), flange, 2.4),
            AL,
            z(a.cover_z + 9.8),
        );
        self.add(
            Carrier,
            Joint::Output,
            plate(
                vec![[-0.5, 6.], [0.5, 6.], [0.5, 8.], [-0.5, 8.]],
                vec![],
                0.05,
            ),
            ORANGE,
            z(a.depth + 0.02),
        );
        self.plane(3, 71.);
        for t in angles(6) {
            self.stock(
                "m3",
                Fixing,
                Joint::Fixed,
                polar(bolt, t + PI / 6., a.cover_z + 4.),
            );
        }
        self.plane(1, -100.);
        for t in angles(6) {
            self.stock(
                "m3",
                Fixing,
                Joint::Fixed,
                polar(bolt, t + PI / 6., a.back - 3.)
                    .with_rotation(Quat::from_rotation_x(std::f32::consts::PI)),
            );
        }
    }
}
pub fn regenerate(
    mut commands: Commands,
    mut b: ResMut<Bench>,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
    stock: Res<Stock>,
    old: Query<Entity, With<Body>>,
    mut last: Local<Option<bool>>,
) {
    let d: Design = b.p.design;
    let stock_sun = d.stock(&b.p.conditions);
    if b.last_design == Some(d) && *last == Some(stock_sun) {
        return;
    }
    *last = Some(stock_sun);
    b.last_design = Some(d);
    for e in &old {
        commands.entity(e).despawn()
    }
    Build {
        cmds: &mut commands,
        meshes: &mut meshes,
        mats: &mut mats,
        stock: &stock,
        center: b.a.depth / 2.,
        layer: 0,
        offset: 0.,
    }
    .make(&b.p, &b.a)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn cutaway_keeps_the_magnet_array_on_the_shaft() {
        let mut app = App::new();
        // Match the Mesh3d requirement installed by Bevy's VisibilityPlugin
        // without creating a window or render device in the test.
        app.register_required_components::<Mesh3d, Visibility>()
            .init_resource::<Assets<Mesh>>()
            .init_resource::<Assets<StandardMaterial>>()
            .init_resource::<Bench>()
            .add_systems(Startup, load_stock)
            .add_systems(Update, (regenerate, sync, section_meshes).chain());
        for (family, stack) in [(Family::Planetary, 20), (Family::Cycloidal, 30)] {
            {
                let mut b = app.world_mut().resource_mut::<Bench>();
                b.change_view(View::Cutaway);
                b.p.design.family = family;
                b.p.design.stack = stack;
                b.update_metrics();
                b.run = steps_core::Model::new(&b.a, &b.p.design, &b.p.conditions).run(
                    b.p.spec,
                    0.1,
                    &Default::default(),
                );
                b.segment = steps_core::Segment::Motion;
            }
            for (depth, head) in [(0.1, 0.), (0.44, 0.31), (0.9, 0.76)] {
                let mut b = app.world_mut().resource_mut::<Bench>();
                b.cut_depth = depth;
                b.seek(head);
                let q = Quat::from_rotation_z(b.angle.rem_euclid(TAU) as f32);
                if head > 0. {
                    assert!(b.angle > 0.);
                }
                let count = b.p.design.poles * stack.div_ceil(20);
                app.update();
                let world = app.world_mut();
                let mut blocks = 0;
                let mut markers = 0;
                for (body, tr, vis, index) in world
                    .query::<(&Body, &Transform, &Visibility, Has<PoleIndex>)>()
                    .iter(world)
                {
                    if body.g == Group::Magnet {
                        assert_eq!(*vis, Visibility::Visible);
                        assert!((tr.translation - q * body.rest.translation).length() < 1e-6);
                        assert!(tr.rotation.abs_diff_eq(q * body.rest.rotation, 1e-5));
                        if index {
                            markers += 1;
                        } else {
                            blocks += 1;
                        }
                    } else if body.g == Group::Stator {
                        assert!(tr.translation.abs_diff_eq(body.rest.translation, 1e-6));
                        assert!(tr.rotation.abs_diff_eq(body.rest.rotation, 1e-5));
                    }
                }
                assert_eq!(blocks, count);
                assert_eq!(markers, 1);
            }
            app.world_mut()
                .resource_mut::<Bench>()
                .hidden
                .push(Group::Magnet);
            app.update();
            let world = app.world_mut();
            assert!(
                world
                    .query::<(&Body, &Visibility)>()
                    .iter(world)
                    .all(|(body, v)| body.g != Group::Magnet || *v == Visibility::Hidden)
            );
        }
    }
}
