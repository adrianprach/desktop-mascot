use glam::{IVec3, Vec2, Vec3};
use std::collections::HashMap;

pub type V3 = Vec3;

#[inline]
pub fn rgb(r: f32, g: f32, b: f32) -> V3 {
    Vec3::new(r, g, b) / 255.0
}

#[inline]
pub fn mix(a: f32, b: f32, t: f32) -> f32 {
    a + (b - a) * t
}

/// Smoothstep matching Swift's `smooth(_ a, _ b, _ x)`: works for both `a < b` and `a > b`.
#[inline]
pub fn smooth(a: f32, b: f32, x: f32) -> f32 {
    let t = ((x - a) / (b - a)).clamp(0.0, 1.0);
    t * t * (3.0 - 2.0 * t)
}

/// Triangles with a colour at every point. Lengths are in body heights, Y up, facing +Z.
#[derive(Clone, Debug, Default)]
pub struct Mesh {
    pub points: Vec<V3>,
    pub colors: Vec<V3>,
    pub uvs: Vec<Vec2>,
    pub tris: Vec<u32>,
    /// Line weight at each point; empty means full (1.0).
    pub ink: Vec<f32>,
    /// Normals of parts already joined, so touching parts do not smooth into each other.
    settled: Vec<V3>,
}

impl Mesh {
    pub fn add(&mut self, other: &Mesh) {
        if self.settled.is_empty() && !self.points.is_empty() {
            self.settled = self.normals();
        }
        self.settled.extend(other.normals());
        if self.ink.len() < self.points.len() {
            self.ink.resize(self.points.len(), 1.0);
        }
        if other.ink.is_empty() {
            self.ink.resize(self.ink.len() + other.points.len(), 1.0);
        } else {
            self.ink.extend_from_slice(&other.ink);
        }
        let base = self.points.len() as u32;
        self.points.extend_from_slice(&other.points);
        self.colors.extend_from_slice(&other.colors);
        self.uvs.extend_from_slice(&other.uvs);
        self.tris.extend(other.tris.iter().map(|i| i + base));
    }

    /// Normals averaged at shared positions, so outlines stay closed.
    pub fn normals(&self) -> Vec<V3> {
        if !self.settled.is_empty() {
            return self.settled.clone();
        }
        let key = |p: V3| {
            IVec3::new(
                (p.x * 20000.0).round() as i32,
                (p.y * 20000.0).round() as i32,
                (p.z * 20000.0).round() as i32,
            )
        };
        let mut sums: HashMap<IVec3, V3> = HashMap::new();
        for tri in self.tris.chunks_exact(3) {
            let a = self.points[tri[0] as usize];
            let b = self.points[tri[1] as usize];
            let c = self.points[tri[2] as usize];
            let n = (b - a).cross(c - a);
            for p in [a, b, c] {
                *sums.entry(key(p)).or_insert(Vec3::ZERO) += n;
            }
        }
        self.points
            .iter()
            .map(|&p| {
                let n = sums.get(&key(p)).copied().unwrap_or(Vec3::Y);
                if n.length() > 1e-12 {
                    n.normalize()
                } else {
                    Vec3::Y
                }
            })
            .collect()
    }

    /// The same piece moved from its modelled place to where its joint puts it.
    pub fn moved(&self, from: V3, scale: V3, to: V3) -> Mesh {
        let mut m = self.clone();
        m.settled = self
            .normals()
            .into_iter()
            .map(|n| (n / scale).normalize_or_zero())
            .collect();
        m.points = self.points.iter().map(|&p| (p - from) * scale + to).collect();
        if scale != Vec3::ONE {
            let mean = (scale.x + scale.y + scale.z) / 3.0;
            let src = if self.ink.is_empty() {
                vec![1.0; self.points.len()]
            } else {
                self.ink.clone()
            };
            m.ink = src.into_iter().map(|w| w * mean).collect();
        }
        m
    }

    /// Turn triangles outward based on signed volume.
    pub fn face_out(&mut self) {
        let mut volume = 0.0f32;
        for tri in self.tris.chunks_exact(3) {
            let a = self.points[tri[0] as usize];
            let b = self.points[tri[1] as usize];
            let c = self.points[tri[2] as usize];
            volume += a.dot(b.cross(c));
        }
        if volume < 0.0 {
            for tri in self.tris.chunks_exact_mut(3) {
                tri.swap(1, 2);
            }
        }
    }

    /// Marks how a piece swings: for hair, spring group; for a tie, looseness; for hands, digit id.
    pub fn swinging(mut self, how: impl Fn(V3) -> f32) -> Self {
        for (i, &p) in self.points.iter().enumerate() {
            self.uvs[i].y = how(p);
        }
        self
    }

    /// Effective ink weights (always matching `points.len()`).
    pub fn ink_values(&self) -> Vec<f32> {
        if self.ink.is_empty() {
            vec![1.0; self.points.len()]
        } else {
            self.ink.clone()
        }
    }
}

/// One cross-section: half-width along `side`, half-depths along `out` in front and behind.
#[derive(Clone, Copy, Debug)]
pub struct Ring {
    pub c: V3,
    pub side: V3,
    pub out: V3,
    pub w: f32,
    pub front: f32,
    pub back: f32,
    pub color: V3,
}

pub fn skin_rings(rings: &[Ring], segments: usize, shape: impl Fn(usize, f32) -> f32) -> Mesh {
    let mut m = Mesh::default();
    let put = |m: &mut Mesh, p: V3, c: V3| {
        m.points.push(p);
        m.colors.push(c);
        m.uvs.push(Vec2::ZERO);
    };
    put(&mut m, rings[0].c, rings[0].color);
    for (i, r) in rings.iter().enumerate() {
        for k in 0..segments {
            let a = (k as f32) / (segments as f32) * std::f32::consts::TAU;
            let s = shape(i, a);
            let sa = a.sin();
            let depth = if sa > 0.0 { r.front } else { r.back };
            put(
                &mut m,
                r.c + r.side * a.cos() * r.w * s + r.out * sa * depth * s,
                r.color,
            );
        }
    }
    put(&mut m, rings[rings.len() - 1].c, rings[rings.len() - 1].color);
    let n = segments as u32;
    let last = (m.points.len() - 1) as u32;
    for k in 0..n {
        m.tris.extend_from_slice(&[0, 1 + (k + 1) % n, 1 + k]);
    }
    for i in 0..(rings.len() as u32 - 1) {
        for k in 0..n {
            let a = 1 + i * n + k;
            let b = 1 + i * n + (k + 1) % n;
            m.tris.extend_from_slice(&[a, b, a + n, b, b + n, a + n]);
        }
    }
    for k in 0..n {
        m.tris
            .extend_from_slice(&[last, last - n + k, last - n + (k + 1) % n]);
    }
    m.face_out();
    m
}

pub fn curve(p: &[V3], t: f32) -> V3 {
    let x = t.clamp(0.0, 1.0) * (p.len() - 1) as f32;
    let i = (x as usize).min(p.len() - 2);
    let f = x - i as f32;
    let a = p[i.saturating_sub(1)];
    let b = p[i];
    let c = p[i + 1];
    let d = p[(i + 2).min(p.len() - 1)];
    let f2 = f * f;
    let f3 = f2 * f;
    let q0 = 2.0 * b;
    let q1 = (c - a) * f;
    let q2 = (2.0 * a - 5.0 * b + 4.0 * c - d) * f2;
    let q3 = (3.0 * b - a - 3.0 * c + d) * f3;
    (q0 + q1 + q2 + q3) * 0.5
}

pub fn curve_f32(v: &[f32], t: f32) -> f32 {
    let pts: Vec<V3> = v.iter().map(|&x| Vec3::new(x, 0.0, 0.0)).collect();
    curve(&pts, t).x
}

/// Upright solid from `(height, half-width, front depth, back depth)`.
pub fn stack(
    rows: &[(f32, f32, f32, f32)],
    x: f32,
    z: f32,
    color: V3,
    steps: usize,
    segments: usize,
) -> Mesh {
    let ys: Vec<f32> = rows.iter().map(|r| r.0).collect();
    let ws: Vec<f32> = rows.iter().map(|r| r.1).collect();
    let fs: Vec<f32> = rows.iter().map(|r| r.2).collect();
    let bs: Vec<f32> = rows.iter().map(|r| r.3).collect();
    let count = (rows.len() - 1) * steps;
    let mut rings = Vec::with_capacity(count + 1);
    for i in 0..=count {
        let t = i as f32 / count as f32;
        rings.push(Ring {
            c: Vec3::new(x, curve_f32(&ys, t), z),
            side: Vec3::X,
            out: Vec3::Z,
            w: curve_f32(&ws, t).max(0.0003),
            front: curve_f32(&fs, t).max(0.0003),
            back: curve_f32(&bs, t).max(0.0003),
            color,
        });
    }
    skin_rings(&rings, segments, |_, _| 1.0)
}

/// A limb, strand or ribbon along a curve. `sizes` are `(half-width, half-thickness)`.
#[allow(clippy::too_many_arguments)]
pub fn strand(
    path: &[V3],
    sizes: &[(f32, f32)],
    color: V3,
    tip: Option<V3>,
    steps: usize,
    segments: usize,
    tapered: bool,
    out: impl Fn(V3) -> V3,
) -> Mesh {
    let ws: Vec<f32> = sizes.iter().map(|s| s.0).collect();
    let hs: Vec<f32> = sizes.iter().map(|s| s.1).collect();
    let mut rings = Vec::with_capacity(steps + 1);
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let p = curve(path, t);
        let d = (curve(path, (t + 0.02).min(1.0)) - curve(path, (t - 0.02).max(0.0))).normalize();
        let o0 = out(p);
        let o = (o0 - d * o0.dot(d)).normalize();
        let w = curve_f32(&ws, t).max(0.0004);
        let h = curve_f32(&hs, t).max(0.0004);
        let c = match tip {
            Some(tc) => color + (tc - color) * t * t,
            None => color,
        };
        rings.push(Ring {
            c: p,
            side: d.cross(o).normalize(),
            out: o,
            w,
            front: h,
            back: h,
            color: c,
        });
    }
    let mut m = skin_rings(&rings, segments, |_, _| 1.0);
    if tapered {
        let mut ink = Vec::with_capacity(m.points.len());
        ink.push(0.0);
        for (i, r) in rings.iter().enumerate() {
            let t = i as f32 / steps as f32;
            let wt = smooth(0.02, 0.22, t) * (r.w / 0.009).clamp(0.12, 1.0);
            ink.extend(std::iter::repeat_n(wt, segments));
        }
        ink.push(0.0);
        m.ink = ink;
    }
    m
}

pub fn ball(c: V3, r: V3, color: V3) -> Mesh {
    let mut rings = Vec::with_capacity(13);
    for i in 0..=12 {
        let a = i as f32 / 12.0 * std::f32::consts::PI;
        let s = a.sin().max(0.01);
        rings.push(Ring {
            c: c + Vec3::new(0.0, -a.cos() * r.y, 0.0),
            side: Vec3::X,
            out: Vec3::Z,
            w: r.x * s,
            front: r.z * s,
            back: r.z * s,
            color,
        });
    }
    skin_rings(&rings, 20, |_, _| 1.0)
}

impl Mesh {
    /// A box from its middle and half sizes, rounded a little so the outline stays closed at the corners.
    /// Exact port of `Mesh.box` in `mac/Sources/Habits.swift`.
    pub fn add_box(&mut self, c: V3, r: V3, color: V3, lean: f32) {
        let corner = |a: f32| (a.cos().abs().powf(7.0) + a.sin().abs().powf(7.0)).powf(-1.0 / 7.0);
        let e = (r.y * 0.5).min(0.004);
        let t = 0.004f32.min(r.x.min(r.z) * 0.4);
        let rows: [(f32, f32); 6] = [
            (-r.y, t),
            (-r.y + e * 0.25, t * 0.3),
            (-r.y + e, 0.0),
            (r.y - e, 0.0),
            (r.y - e * 0.25, t * 0.3),
            (r.y, t),
        ];
        let rings: Vec<Ring> = rows
            .into_iter()
            .map(|(y, less)| Ring {
                c: c + Vec3::new(0.0, y, -lean * y),
                side: Vec3::X,
                out: Vec3::Z,
                w: (r.x - less).max(0.0005),
                front: (r.z - less).max(0.0005),
                back: (r.z - less).max(0.0005),
                color,
            })
            .collect();
        self.add(&skin_rings(&rings, 40, |_, a| corner(a)));
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn smooth_works_both_directions() {
        assert_eq!(smooth(0.0, 1.0, -1.0), 0.0);
        assert_eq!(smooth(0.0, 1.0, 0.5), 0.5);
        assert_eq!(smooth(0.0, 1.0, 2.0), 1.0);
        // Reversed range: a > b
        assert_eq!(smooth(0.69, 0.56, 0.80), 0.0);
        assert_eq!(smooth(0.69, 0.56, 0.50), 1.0);
        assert!((smooth(0.69, 0.56, 0.625) - 0.5).abs() < 1e-4);
    }

    #[test]
    fn face_out_fixes_inverted_winding() {
        let mut m = ball(Vec3::ZERO, Vec3::splat(0.1), rgb(200.0, 100.0, 100.0));
        // Invert every triangle
        for tri in m.tris.chunks_exact_mut(3) {
            tri.swap(1, 2);
        }
        m.face_out();
        let mut vol = 0.0;
        for tri in m.tris.chunks_exact(3) {
            vol += m.points[tri[0] as usize]
                .dot(m.points[tri[1] as usize].cross(m.points[tri[2] as usize]));
        }
        assert!(vol > 0.0);
    }

    #[test]
    fn primitives_have_finite_normals_and_triangles() {
        let s = stack(
            &[(0.0, 0.1, 0.1, 0.1), (0.5, 0.08, 0.08, 0.08)],
            0.0,
            0.0,
            rgb(100.0, 120.0, 140.0),
            4,
            16,
        );
        assert!(!s.tris.is_empty());
        assert!(s.normals().iter().all(|n| n.is_finite()));

        let st = strand(
            &[Vec3::ZERO, Vec3::new(0.0, -0.1, 0.02), Vec3::new(0.0, -0.2, 0.0)],
            &[(0.02, 0.01), (0.015, 0.01), (0.001, 0.001)],
            rgb(90.0, 90.0, 90.0),
            Some(rgb(140.0, 140.0, 140.0)),
            12,
            10,
            true,
            |_| Vec3::Z,
        );
        assert_eq!(st.ink.len(), st.points.len());
        assert!(st.normals().iter().all(|n| n.is_finite()));
    }
}
