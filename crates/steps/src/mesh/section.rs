//! Clip a closed, indexed display solid in its own coordinates. Positions are
//! already in metres. Preserve the original mesh for normal views and picking.
use super::*;

// The section plane runs parallel to the shaft (Z). Its normal points toward
// the material removed. Only generated concentric solids use this operation.
pub fn clip(mesh: &Mesh, normal: Vec3, distance: f32, cut_color: [f32; 4]) -> Mesh {
    let pos = mesh
        .attribute(Mesh::ATTRIBUTE_POSITION)
        .unwrap()
        .as_float3()
        .unwrap();
    let normals = mesh
        .attribute(Mesh::ATTRIBUTE_NORMAL)
        .unwrap()
        .as_float3()
        .unwrap();
    let Some(Indices::U32(indices)) = mesh.indices() else {
        unreachable!("Solid uses u32 indices")
    };
    let mut result = Solid::default();
    let mut edges = Vec::new();
    let mut polygon = Vec::with_capacity(4);
    for tri in indices.as_chunks::<3>().0 {
        polygon.clear();
        let mut ends = [Vec3::ZERO; 2];
        let mut intersections = 0;
        for k in 0..3 {
            let i = tri[k] as usize;
            let j = tri[(k + 1) % 3] as usize;
            let a = Vec3::from(pos[i]);
            let b = Vec3::from(pos[j]);
            let da = a.dot(normal) - distance;
            let db = b.dot(normal) - distance;
            if da <= 0. {
                polygon.push((a, Vec3::from(normals[i])));
            }
            if (da <= 0.) != (db <= 0.) {
                let t = da / (da - db);
                let p = a.lerp(b, t);
                let n = Vec3::from(normals[i]).lerp(Vec3::from(normals[j]), t);
                polygon.push((p, n.normalize_or_zero()));
                ends[intersections] = p;
                intersections += 1;
            }
        }
        if intersections == 2 && ends[0].z != ends[1].z {
            if ends[0].z > ends[1].z {
                ends.swap(0, 1);
            }
            edges.push(ends);
        }
        let start = result.xyz.len() as u32;
        for &(p, n) in &polygon {
            result.xyz.push(p.to_array());
            result.normal.push(n.to_array());
        }
        for i in 2..polygon.len() as u32 {
            result.ix.extend([start, start + i - 1, start + i]);
        }
    }
    // The returned vertex colors multiply the finish in Bevy's PBR shader.
    // New cap vertices represent uncoated metal exposed through the finish.
    let mut colors = vec![[1.0; 4]; result.xyz.len()];
    cap(&mut result, normal, &edges);
    colors.resize(result.xyz.len(), cut_color);
    result
        .build()
        .with_inserted_attribute(Mesh::ATTRIBUTE_COLOR, colors)
}

/// Fill only solid intervals in each axial band. Even/odd pairs leave the
/// central bore and any smaller pockets crossed by the plane open.
fn cap(solid: &mut Solid, normal: Vec3, edges: &[[Vec3; 2]]) {
    let along = Vec3::Z.cross(normal);
    let mut levels: Vec<_> = edges.iter().flatten().map(|p| p.z).collect();
    levels.sort_unstable_by(f32::total_cmp);
    levels.dedup();
    let mut spans = Vec::new();
    for band in levels.windows(2) {
        let (lo, hi) = (band[0], band[1]);
        spans.clear();
        for &[a, b] in edges {
            if a.z <= lo && b.z >= hi {
                let at = |z: f32| a.lerp(b, (z - a.z) / (b.z - a.z));
                spans.push([at(lo), at(hi)]);
            }
        }
        let key = |e: &[Vec3; 2]| (e[0] + e[1]).dot(along);
        spans.sort_unstable_by(|a, b| key(a).total_cmp(&key(b)));
        for &[a, b] in spans.as_chunks::<2>().0 {
            let first = solid.xyz.len() as u32;
            for p in [a[0], b[0], b[1], a[1]] {
                solid.xyz.push(p.to_array());
                solid.normal.push(normal.to_array());
            }
            solid
                .ix
                .extend([first, first + 1, first + 2, first, first + 2, first + 3]);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    #[test]
    fn section_closes_the_wall_and_leaves_the_bore_open() {
        let original = plate(circle(50.), vec![circle(30.)], 10.).build();
        for n in [Vec3::X, Vec3::Y, Vec3::new(0.6, 0.8, 0.)] {
            let cut = clip(&original, n, 0., [1.; 4]);
            let p = cut
                .attribute(Mesh::ATTRIBUTE_POSITION)
                .unwrap()
                .as_float3()
                .unwrap();
            assert!(p.iter().all(|v| Vec3::from(*v).dot(n) < 1e-7));
            let Some(Indices::U32(indices)) = cut.indices() else {
                panic!()
            };
            let mut area = 0.;
            for triangle in indices.as_chunks::<3>().0 {
                let [a, b, c] = triangle.map(|i| Vec3::from(p[i as usize]));
                if [a, b, c].iter().all(|v| v.dot(n).abs() < 1e-7) {
                    area += (b - a).cross(c - a).dot(n) * 0.5;
                }
            }
            assert!((area - 0.0004).abs() < 1e-6, "section area {area}");
        }
    }
}
