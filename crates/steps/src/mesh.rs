//! Solid display meshes. Shop dimensions enter in mm and leave in meters.
pub mod section;
use bevy::{
    asset::RenderAssetUsages, mesh::Indices, prelude::*, render::render_resource::PrimitiveTopology,
};
use std::collections::HashMap;
use std::f64::consts::TAU;
pub type Loop = Vec<[f64; 2]>;
pub fn circle(r: f64) -> Loop {
    at(r, 0., 0., 96)
}
pub fn at(r: f64, x: f64, y: f64, n: usize) -> Loop {
    (0..n)
        .map(|i| {
            let a = i as f64 * TAU / n as f64;
            [r * a.cos() + x, r * a.sin() + y]
        })
        .collect()
}
pub fn pattern(n: u32, r: f64, hole: f64, phase: f64) -> Vec<Loop> {
    (0..n)
        .map(|i| {
            let t = i as f64 * TAU / n as f64 + phase;
            at(hole, r * t.cos(), r * t.sin(), 40)
        })
        .collect()
}
#[derive(Default)]
pub struct Solid {
    xyz: Vec<[f32; 3]>,
    normal: Vec<[f32; 3]>,
    ix: Vec<u32>,
}
impl Solid {
    pub fn build(self) -> Mesh {
        Mesh::new(
            PrimitiveTopology::TriangleList,
            RenderAssetUsages::default(),
        )
        .with_inserted_attribute(Mesh::ATTRIBUTE_POSITION, self.xyz)
        .with_inserted_attribute(Mesh::ATTRIBUTE_NORMAL, self.normal)
        .with_inserted_indices(Indices::U32(self.ix))
    }
    fn point(&mut self, p: Vec3, n: Vec3) {
        self.xyz.push((p * 0.001).to_array());
        self.normal.push(n.to_array())
    }
    fn quad(&mut self, ps: [Vec3; 4], ns: [Vec3; 4]) {
        let i = self.xyz.len() as u32;
        for k in 0..4 {
            self.point(ps[k], ns[k])
        }
        self.ix.extend([i, i + 1, i + 2, i, i + 2, i + 3]);
    }
    pub fn plate(&mut self, outer: Loop, holes: Vec<Loop>, z: f64, h: f64) {
        let mut points = Vec::new();
        let mut cuts = Vec::new();
        let mut sides = Vec::new();
        for (i, mut pts) in std::iter::once(outer).chain(holes).enumerate() {
            if pts.len() < 3 {
                continue;
            }
            let area = pts
                .iter()
                .zip(pts.iter().cycle().skip(1))
                .map(|(a, b)| a[0] * b[1] - a[1] * b[0])
                .sum::<f64>();
            if (area > 0.) != (i == 0) {
                pts.reverse()
            }
            if i > 0 {
                cuts.push(points.len() / 2)
            }
            let mut corners = Vec::new();
            for [x, y] in pts {
                points.extend([x, y]);
                corners.push(Vec3::new(x as f32, y as f32, z as f32))
            }
            sides.push(corners)
        }
        let Ok(tris) = earcutr::earcut(&points, &cuts, 2) else {
            return;
        };
        let v = Vec3::Z * h as f32;
        for face in 0..2 {
            let base = self.xyz.len() as u32;
            for p in sides.iter().flatten() {
                self.point(
                    *p + v * face as f32,
                    if face == 1 { Vec3::Z } else { Vec3::NEG_Z },
                )
            }
            for tri in tris.as_chunks::<3>().0 {
                let [a, b, c] = [tri[0], tri[1], tri[2]];
                let positive = (points[b * 2] - points[a * 2])
                    * (points[c * 2 + 1] - points[a * 2 + 1])
                    > (points[c * 2] - points[a * 2]) * (points[b * 2 + 1] - points[a * 2 + 1]);
                let t = if positive == (face == 1) {
                    [a, b, c]
                } else {
                    [a, c, b]
                };
                self.ix.extend(t.map(|i| base + i as u32))
            }
        }
        for side in sides {
            for (&a, &b) in side.iter().zip(side.iter().cycle().skip(1)) {
                let n = (b - a).cross(v).normalize_or_zero();
                self.quad([a, b, b + v, a + v], [n; 4]);
            }
        }
    }
    /// Beveled concentric part. Closed profile runs along bottom, outside, top, inside.
    pub fn ring(&mut self, inner: f64, outer: f64, z: f64, h: f64, bevel: f64) {
        if outer <= inner || h <= 0. {
            return;
        }
        let b = bevel.min(h * 0.42).min((outer - inner) * 0.42);
        let prof = [
            (inner + b, z),
            (outer - b, z),
            (outer, z + b),
            (outer, z + h - b),
            (outer - b, z + h),
            (inner + b, z + h),
            (inner, z + h - b),
            (inner, z + b),
        ];
        for (&(r1, z1), &(r2, z2)) in prof.iter().zip(prof.iter().cycle().skip(1)) {
            if r1 == r2 && z1 == z2 {
                continue;
            }
            let point = |a: f64, r: f64, z: f64| {
                Vec3::new((a.cos() * r) as f32, (a.sin() * r) as f32, z as f32)
            };
            let norm = |a: f64| point(a, z2 - z1, r1 - r2).normalize_or_zero();
            for i in 0..128 {
                let a = TAU * i as f64 / 128.;
                let c = a + TAU / 128.;
                self.quad(
                    [
                        point(a, r1, z1),
                        point(c, r1, z1),
                        point(c, r2, z2),
                        point(a, r2, z2),
                    ],
                    [norm(a), norm(c), norm(c), norm(a)],
                )
            }
        }
    }
    pub fn coil(&mut self, x: f64, w: f64, z0: f64, z1: f64, r: f64, b: f64) {
        let mut rings = Vec::new();
        // Rounded rectangular loop in the tangential / axial plane of each tooth.
        let b = b.min(w).min((z1 - z0) * 0.5);
        for (k, (y, z)) in [
            (w - b, z1 - b),
            (-w + b, z1 - b),
            (-w + b, z0 + b),
            (w - b, z0 + b),
        ]
        .into_iter()
        .enumerate()
        {
            for j in 0..=6 {
                let a = TAU * (k as f64 + j as f64 / 6.) / 4.;
                let slope = Vec3::new(0., a.cos() as f32, a.sin() as f32);
                let p = Vec3::new(x as f32, y as f32, z as f32) + slope * b as f32;
                rings.push((p, slope));
            }
        }
        for (&(p, u), &(q, v)) in rings.iter().zip(rings.iter().cycle().skip(1)) {
            for j in 0..10 {
                let n = |t: usize, s: Vec3| {
                    let a = std::f32::consts::TAU * t as f32 / 10.;
                    s * a.cos() + Vec3::X * a.sin()
                };
                let [a, b, c, d] = [n(j, u), n(j, v), n(j + 1, v), n(j + 1, u)];
                let r = r as f32;
                self.quad([p + a * r, q + b * r, q + c * r, p + d * r], [a, b, c, d]);
            }
        }
    }
}
pub fn ring(i: f64, o: f64, h: f64, b: f64) -> Solid {
    let mut s = Solid::default();
    s.ring(i, o, -h * 0.5, h, b);
    s
}
pub fn plate(outer: Loop, holes: Vec<Loop>, h: f64) -> Solid {
    let mut s = Solid::default();
    s.plate(outer, holes, -h * 0.5, h);
    s
}
pub fn material(rgb: u32, metallic: f32, rough: f32) -> StandardMaterial {
    StandardMaterial {
        base_color: Color::srgb_u8((rgb >> 16) as u8, (rgb >> 8) as u8, rgb as u8),
        metallic,
        perceptual_roughness: rough,
        ..default()
    }
}
#[derive(Clone)]
pub struct Surface {
    pub mesh: Handle<Mesh>,
    pub basic: Handle<StandardMaterial>,
    pub active: Handle<StandardMaterial>,
}
impl Surface {
    pub fn new(
        mesh: Mesh,
        mut mat: StandardMaterial,
        meshes: &mut Assets<Mesh>,
        mats: &mut Assets<StandardMaterial>,
    ) -> Self {
        let basic = mats.add(mat.clone());
        mat.base_color = mat.base_color.mix(&Color::srgb(0.12, 0.41, 0.86), 0.63);
        mat.emissive = LinearRgba::rgb(0.008, 0.046, 0.18);
        Self {
            mesh: meshes.add(mesh),
            basic,
            active: mats.add(mat),
        }
    }
}
#[derive(Resource, Default)]
pub struct Stock(pub HashMap<&'static str, Vec<Surface>>);
/// Sculta writes meters with the part axis on +Y. Restore +Z and bake node transforms
/// once, merging shared materials. Instances then share Bevy geometry.
pub fn load_stock(
    mut commands: Commands,
    mut meshes: ResMut<Assets<Mesh>>,
    mut mats: ResMut<Assets<StandardMaterial>>,
) {
    let mut stock = Stock::default();
    macro_rules! item {
        ($k:literal) => {
            (
                $k,
                include_bytes!(concat!("../../../assets/models/", $k, ".glb")).as_slice(),
            )
        };
    }
    for (name, bytes) in [
        item!("688"),
        item!("608"),
        item!("6002"),
        item!("6805"),
        item!("6806"),
        item!("m10"),
        item!("m20"),
        item!("sense"),
        item!("d4"),
        item!("d8"),
        item!("sun20"),
        item!("clip"),
        item!("m3"),
        item!("spacer"),
        item!("n1"),
        item!("r4"),
    ] {
        let glb = gltf::Gltf::from_slice(bytes).expect("checked Sculta GLB");
        let mut batches = std::collections::BTreeMap::<usize, (Solid, StandardMaterial)>::new();
        for node in glb.nodes() {
            let Some(mesh) = node.mesh() else { continue };
            let matrix = Mat4::from_rotation_x(std::f32::consts::FRAC_PI_2)
                * Mat4::from_cols_array_2d(&node.transform().matrix());
            for prim in mesh.primitives() {
                let reader = prim.reader(|_| glb.blob.as_deref());
                let m = prim.material();
                let pbr = m.pbr_metallic_roughness();
                let [r, g, b, _] = pbr.base_color_factor();
                let (s, _) = batches
                    .entry(m.index().unwrap_or_default())
                    .or_insert_with(|| {
                        (
                            Solid::default(),
                            StandardMaterial {
                                base_color: Color::linear_rgb(r, g, b),
                                metallic: pbr.metallic_factor(),
                                perceptual_roughness: pbr.roughness_factor(),
                                ..default()
                            },
                        )
                    });
                let offset = s.xyz.len() as u32;
                for v in reader.read_positions().unwrap() {
                    s.xyz
                        .push(matrix.transform_point3(Vec3::from_array(v)).to_array())
                }
                for n in reader.read_normals().unwrap() {
                    s.normal.push(
                        matrix
                            .transform_vector3(Vec3::from_array(n))
                            .normalize_or_zero()
                            .to_array(),
                    )
                }
                if let Some(ids) = reader.read_indices() {
                    s.ix.extend(ids.into_u32().map(|i| i + offset))
                } else {
                    s.ix.extend(offset..s.xyz.len() as u32)
                }
            }
        }
        stock.0.insert(
            name,
            batches
                .into_values()
                .map(|(m, mat)| Surface::new(m.build(), mat, &mut meshes, &mut mats))
                .collect(),
        );
    }
    commands.insert_resource(stock);
}
