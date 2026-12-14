//! Maillage indexé : soudure des sommets, adjacence d'arêtes, composantes,
//! simplification d'affichage par regroupement en grille.

use std::collections::HashMap;

use crate::error::{Error, Result};
use crate::math::V3;

#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub positions: Vec<[f32; 3]>,
    pub triangles: Vec<[u32; 3]>,
    pub dropped_degenerate: u64,
}

#[derive(Clone, Copy, Debug)]
pub struct EdgeRec {
    pub a: u32,
    pub b: u32,
    pub faces: u32,
    pub crease: bool,
    pub boundary: bool,
}

#[derive(Debug, Default)]
pub struct Adjacency {
    pub edges: Vec<EdgeRec>,
    pub boundary: usize,
    pub non_manifold: usize,
    pub inconsistent: usize,
}

pub fn face_normal(a: [f32; 3], b: [f32; 3], c: [f32; 3]) -> [f32; 3] {
    let u = [b[0] - a[0], b[1] - a[1], b[2] - a[2]];
    let v = [c[0] - a[0], c[1] - a[1], c[2] - a[2]];
    let n = [
        u[1] * v[2] - u[2] * v[1],
        u[2] * v[0] - u[0] * v[2],
        u[0] * v[1] - u[1] * v[0],
    ];
    let l = (n[0] * n[0] + n[1] * n[1] + n[2] * n[2]).sqrt();
    if l > 1e-20 {
        [n[0] / l, n[1] / l, n[2] / l]
    } else {
        [0.0, 0.0, 1.0]
    }
}

impl Mesh {
    /// Construit un maillage indexé à partir d'une « soupe » de triangles.
    /// Les sommets quasi identiques sont soudés (tolérance relative au diamètre).
    /// `progress` reçoit une fraction 0..1 ; renvoyer `false` annule l'opération.
    pub fn from_soup(
        soup: Vec<[[f32; 3]; 3]>,
        weld_rel: f64,
        progress: &mut dyn FnMut(f32) -> bool,
    ) -> Result<Mesh> {
        let mut mesh = Mesh::default();
        if soup.is_empty() {
            return Ok(mesh);
        }
        let mut mn = V3::new(f64::MAX, f64::MAX, f64::MAX);
        let mut mx = V3::new(f64::MIN, f64::MIN, f64::MIN);
        for t in &soup {
            for p in t {
                let v = V3::from_arr(*p);
                mn = mn.min(v);
                mx = mx.max(v);
            }
        }
        let diag = mx.sub(mn).len().max(1e-9);
        let eps = (diag * weld_rel).max(1e-9);
        let mut map: HashMap<(i64, i64, i64), u32> = HashMap::new();
        let total = soup.len();
        for (i, t) in soup.iter().enumerate() {
            if i % 8192 == 0 && !progress(i as f32 / total as f32) {
                return Err(Error::Cancelled);
            }
            let mut idx = [0u32; 3];
            for k in 0..3 {
                let p = t[k];
                let key = (
                    (p[0] as f64 / eps).round() as i64,
                    (p[1] as f64 / eps).round() as i64,
                    (p[2] as f64 / eps).round() as i64,
                );
                let next = mesh.positions.len() as u32;
                let e = map.entry(key).or_insert_with(|| {
                    mesh.positions.push(p);
                    next
                });
                idx[k] = *e;
            }
            if idx[0] == idx[1] || idx[1] == idx[2] || idx[0] == idx[2] {
                mesh.dropped_degenerate += 1;
                continue;
            }
            let a = V3::from_arr(mesh.positions[idx[0] as usize]);
            let b = V3::from_arr(mesh.positions[idx[1] as usize]);
            let c = V3::from_arr(mesh.positions[idx[2] as usize]);
            if b.sub(a).cross(c.sub(a)).len() <= 1e-18 {
                mesh.dropped_degenerate += 1;
                continue;
            }
            mesh.triangles.push(idx);
        }
        progress(1.0);
        Ok(mesh)
    }

    pub fn bounds(&self) -> Option<(V3, V3)> {
        if self.positions.is_empty() {
            return None;
        }
        let mut mn = V3::new(f64::MAX, f64::MAX, f64::MAX);
        let mut mx = V3::new(f64::MIN, f64::MIN, f64::MIN);
        for p in &self.positions {
            let v = V3::from_arr(*p);
            mn = mn.min(v);
            mx = mx.max(v);
        }
        Some((mn, mx))
    }

    /// Adjacence des arêtes : frontières, arêtes non-manifold, plis marqués.
    pub fn adjacency(&self) -> Adjacency {
        struct Acc {
            count: u32,
            same_dir: u32,
            first_forward: bool,
            n0: [f32; 3],
            crease: bool,
        }
        let mut map: HashMap<(u32, u32), Acc> = HashMap::new();
        for t in &self.triangles {
            let n = face_normal(
                self.positions[t[0] as usize],
                self.positions[t[1] as usize],
                self.positions[t[2] as usize],
            );
            for k in 0..3 {
                let a = t[k];
                let b = t[(k + 1) % 3];
                let key = (a.min(b), a.max(b));
                let forward = a < b;
                let e = map.entry(key).or_insert(Acc {
                    count: 0,
                    same_dir: 0,
                    first_forward: forward,
                    n0: n,
                    crease: false,
                });
                e.count += 1;
                if e.count > 1 {
                    if forward == e.first_forward {
                        e.same_dir += 1;
                    }
                    let d = n[0] * e.n0[0] + n[1] * e.n0[1] + n[2] * e.n0[2];
                    if d < 0.883 {
                        e.crease = true; // angle > ~28°
                    }
                }
            }
        }
        let mut adj = Adjacency::default();
        for ((a, b), e) in map {
            let boundary = e.count == 1;
            if boundary {
                adj.boundary += 1;
            }
            if e.count > 2 {
                adj.non_manifold += 1;
            }
            if e.count == 2 && e.same_dir == 1 {
                adj.inconsistent += 1;
            }
            adj.edges.push(EdgeRec {
                a,
                b,
                faces: e.count,
                crease: e.crease || e.count > 2,
                boundary,
            });
        }
        adj
    }

    /// Nombre de composantes connexes (« pièces séparées »).
    pub fn components(&self) -> usize {
        let n = self.positions.len();
        if n == 0 {
            return 0;
        }
        let mut parent: Vec<usize> = (0..n).collect();
        fn find(p: &mut [usize], mut x: usize) -> usize {
            while p[x] != x {
                p[x] = p[p[x]];
                x = p[x];
            }
            x
        }
        for t in &self.triangles {
            for k in 0..3 {
                let a = find(&mut parent, t[k] as usize);
                let b = find(&mut parent, t[(k + 1) % 3] as usize);
                if a != b {
                    parent[a] = b;
                }
            }
        }
        let mut roots = std::collections::HashSet::new();
        for i in 0..n {
            roots.insert(find(&mut parent, i));
        }
        roots.len()
    }
}

/// Simplification d'affichage par regroupement de sommets en grille.
/// Uniquement pour le rendu : les analyses utilisent toujours le maillage complet.
pub fn decimate(m: &Mesh, budget: usize) -> (Mesh, bool) {
    if m.triangles.len() <= budget || budget == 0 {
        return (m.clone(), false);
    }
    let Some((mn, mx)) = m.bounds() else {
        return (m.clone(), false);
    };
    let diag = mx.sub(mn).len().max(1e-9) as f32;
    let mut res = (((budget as f32) * 0.5).cbrt() * 2.0) as usize;
    res = res.clamp(2, 240);
    let mut best = m.clone();
    for _ in 0..8 {
        let cell = diag / res as f32;
        // Keep each voxel's output index in insertion order. Iterating a
        // HashMap to write the averaged positions would scramble vertex IDs.
        let mut map: HashMap<(i64, i64, i64), u32> = HashMap::new();
        let mut out = Mesh::default();
        let mut sums: Vec<[f64; 3]> = Vec::new();
        let mut counts: Vec<u32> = Vec::new();
        let mut remap: Vec<u32> = vec![0; m.positions.len()];
        for (i, p) in m.positions.iter().enumerate() {
            let key = (
                ((p[0] - mn.x as f32) / cell).floor() as i64,
                ((p[1] - mn.y as f32) / cell).floor() as i64,
                ((p[2] - mn.z as f32) / cell).floor() as i64,
            );
            let idx = if let Some(&idx) = map.get(&key) {
                idx
            } else {
                let idx = out.positions.len() as u32;
                map.insert(key, idx);
                out.positions.push(*p);
                sums.push([0.0; 3]);
                counts.push(0);
                idx
            };
            let sum = &mut sums[idx as usize];
            sum[0] += p[0] as f64;
            sum[1] += p[1] as f64;
            sum[2] += p[2] as f64;
            counts[idx as usize] += 1;
            remap[i] = idx;
        }
        for (idx, (sum, count)) in sums.iter().zip(counts.iter()).enumerate() {
            let c = *count as f64;
            out.positions[idx] = [
                (sum[0] / c) as f32,
                (sum[1] / c) as f32,
                (sum[2] / c) as f32,
            ];
        }
        for t in &m.triangles {
            let a = remap[t[0] as usize];
            let b = remap[t[1] as usize];
            let c = remap[t[2] as usize];
            if a == b || b == c || a == c {
                continue;
            }
            let area2 = V3::from_arr(out.positions[b as usize])
                .sub(V3::from_arr(out.positions[a as usize]))
                .cross(
                    V3::from_arr(out.positions[c as usize])
                        .sub(V3::from_arr(out.positions[a as usize])),
                )
                .len();
            if area2 <= 1e-18 {
                continue;
            }
            out.triangles.push([a, b, c]);
        }
        if out.triangles.len() < best.triangles.len() {
            best = out.clone();
        }
        if out.triangles.len() <= budget {
            return (out, true);
        }
        if res <= 2 {
            break;
        }
        res = (res * 3 / 4).max(2);
    }
    if best.triangles.len() < m.triangles.len() {
        (best, true)
    } else {
        (m.clone(), false)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn quad_soup() -> Vec<[[f32; 3]; 3]> {
        vec![
            [[0.0, 0.0, 0.0], [1.0, 0.0, 0.0], [1.0, 1.0, 0.0]],
            [[0.0, 0.0, 0.0], [1.0, 1.0, 0.0], [0.0, 1.0, 0.0]],
        ]
    }

    #[test]
    fn soudure_sommets() {
        let m = Mesh::from_soup(quad_soup(), 1e-6, &mut |_| true).unwrap();
        assert_eq!(m.positions.len(), 4);
        assert_eq!(m.triangles.len(), 2);
        let adj = m.adjacency();
        assert_eq!(adj.boundary, 4);
        assert_eq!(m.components(), 1);
    }

    #[test]
    fn degeneres_ignores() {
        let mut s = quad_soup();
        s.push([[0.0, 0.0, 0.0], [0.0, 0.0, 0.0], [1.0, 0.0, 0.0]]);
        let m = Mesh::from_soup(s, 1e-6, &mut |_| true).unwrap();
        assert_eq!(m.dropped_degenerate, 1);
        assert_eq!(m.triangles.len(), 2);
    }

    #[test]
    fn decimation_preserves_vertex_index_order() {
        let source = crate::demo::mesh(crate::demo::DemoKind::Gear);
        let (small, changed) = decimate(&source, 200);
        assert!(changed);
        assert!(small
            .triangles
            .iter()
            .flatten()
            .all(|&index| (index as usize) < small.positions.len()));

        let (mn, mx) = source.bounds().unwrap();
        let diag = mx.sub(mn).len().max(1e-9) as f32;
        let mut res = (((200.0f32 * 0.5).cbrt() * 2.0) as usize).clamp(2, 240);
        let mut matched_ordered_centroids = false;
        for _ in 0..8 {
            let cell = diag / res as f32;
            type Bucket = (u32, [f64; 3], u32);
            let mut buckets: HashMap<(i64, i64, i64), Bucket> = HashMap::new();
            for p in &source.positions {
                let key = (
                    ((p[0] - mn.x as f32) / cell).floor() as i64,
                    ((p[1] - mn.y as f32) / cell).floor() as i64,
                    ((p[2] - mn.z as f32) / cell).floor() as i64,
                );
                let next = buckets.len() as u32;
                let bucket = buckets.entry(key).or_insert((next, [0.0; 3], 0));
                bucket.1[0] += p[0] as f64;
                bucket.1[1] += p[1] as f64;
                bucket.1[2] += p[2] as f64;
                bucket.2 += 1;
            }
            let mut expected = vec![[0.0; 3]; buckets.len()];
            for (_, (index, sum, count)) in buckets {
                expected[index as usize] = [
                    (sum[0] / count as f64) as f32,
                    (sum[1] / count as f64) as f32,
                    (sum[2] / count as f64) as f32,
                ];
            }
            if expected.len() == small.positions.len()
                && expected
                    .iter()
                    .zip(&small.positions)
                    .all(|(a, b)| (0..3).all(|axis| (a[axis] - b[axis]).abs() < 1e-5))
            {
                matched_ordered_centroids = true;
                break;
            }
            if res <= 2 {
                break;
            }
            res = (res * 3 / 4).max(2);
        }
        assert!(
            matched_ordered_centroids,
            "vertex IDs must keep their voxel centroids"
        );
    }
}
