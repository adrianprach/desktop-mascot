//! Open coats, tall boots, dark lenses, the cape and extra locks (port of `mac/Sources/Coats.swift`).

use std::f32::consts::{PI, TAU};

use glam::{Quat, Vec2, Vec3};

use crate::core::body::{
    Body, MaterialKind, ink_color, jacket_color, leather_color, piping_color, skin_color,
    steel_color,
};
use crate::core::hair::SKULL;
use crate::core::mesh::{Mesh, V3, ball, mix, rgb, smooth, stack, strand};
use crate::core::outfit::{flip, pts, throat_skin};
use crate::core::style::{Hair, Pattern, Shoes, Top};

/// A thin piece of cloth with two sides: `f` gives its outer face for u and v from 0 to 1.
/// Swift's defaults are `thick` 0.0035 and `flip` false.
pub fn leaf(
    cols: usize,
    rows: usize,
    thick: f32,
    flip: bool,
    outer: impl Fn(f32, f32) -> V3,
    inner: V3,
    f: impl Fn(f32, f32) -> V3,
) -> Mesh {
    let wide = cols + 1;
    let mut face: Vec<V3> = Vec::with_capacity(wide * (rows + 1));
    let mut tone: Vec<V3> = Vec::with_capacity(wide * (rows + 1));
    for j in 0..=rows {
        for i in 0..=cols {
            let u = i as f32 / cols as f32;
            let v = j as f32 / rows as f32;
            face.push(f(u, v));
            tone.push(outer(u, v));
        }
    }
    let sense = if flip { -1.0 } else { 1.0 };
    let mut under: Vec<V3> = Vec::with_capacity(face.len());
    for j in 0..=rows {
        for i in 0..=cols {
            let at = |i: usize, j: usize| face[j.min(rows) * wide + i.min(cols)];
            let c = (at(i + 1, j) - at(i.saturating_sub(1), j))
                .cross(at(i, j + 1) - at(i, j.saturating_sub(1)));
            let away = if c.length() > 1e-9 {
                c.normalize()
            } else {
                Vec3::Y
            };
            under.push(at(i, j) - away * thick * sense);
        }
    }
    let count = face.len();
    let mut m = Mesh::default();
    m.points = face;
    m.points.extend(under);
    m.colors = tone;
    m.colors.extend(std::iter::repeat_n(inner, count));
    m.uvs = vec![Vec2::ZERO; count * 2];

    let (w, n) = (wide as u32, count as u32);
    let (c, r) = (cols as u32, rows as u32);
    for j in 0..r {
        for i in 0..c {
            let a = j * w + i;
            m.tris
                .extend_from_slice(&[a, a + 1, a + w, a + 1, a + w + 1, a + w]);
            let b = a + n;
            m.tris
                .extend_from_slice(&[b, b + w, b + 1, b + 1, b + w, b + w + 1]);
        }
    }
    let rims: [Vec<u32>; 4] = [
        (0..=c).collect(),
        (0..=r).map(|k| k * w + c).collect(),
        (0..=c).map(|k| r * w + c - k).collect(),
        (0..=r).map(|k| (r - k) * w).collect(),
    ];
    for rim in &rims {
        for pair in rim.windows(2) {
            let (a, b) = (pair[0], pair[1]);
            m.tris.extend_from_slice(&[a, a + n, b, b, a + n, b + n]);
        }
    }
    if flip {
        for tri in m.tris.chunks_exact_mut(3) {
            tri.swap(1, 2);
        }
    }
    m
}

impl Body {
    /// The colour of the hands: skin, or gloves.
    pub(crate) fn palm(&self) -> V3 {
        if self.style.gloves {
            rgb(50.0, 47.0, 52.0)
        } else {
            skin_color()
        }
    }

    // MARK: Coats

    /// A coat open below the waist, with a lining, so his legs show between its edges.
    /// (Swift also takes a lining colour here but never uses it: the inside is a shade of the cloth.)
    fn open_coat(&mut self, cloth: V3, gap: f32, torn: f32) {
        let mut out = stack(&self.blouse, 0.0, 0.0, cloth, 8, 180);
        if torn > 0.0 {
            for p in &mut out.points {
                let a = p.x.atan2(p.z);
                let k = (a * 8.5 + 0.8).sin().abs() * 0.6 + (a * 19.0).sin().abs() * 0.4;
                p.y += torn * k * smooth(0.33, 0.20, p.y);
            }
        }
        let edge = |y: f32| mix(0.004, gap, smooth(0.535, 0.24, y));
        for p in &mut out.points {
            let g = edge(p.y);
            if p.z > 0.0 && p.y < 0.54 && (p.x.abs() - g).abs() < 0.0030 {
                p.x = if p.x < 0.0 { -g } else { g };
            }
        }
        let (top, pattern) = (self.style.top, self.style.top_pattern);
        for (p, color) in out.points.iter().zip(out.colors.iter_mut()) {
            if pattern != Pattern::Plain {
                *color = pattern.on(cloth, p.x.atan2(p.z) * 0.11, p.y);
            }
            if top == Top::Slipped && p.y > 0.648 {
                *color = jacket_color();
            }
            if top == Top::Officer && p.y > 0.2170 && p.y < 0.2270 {
                *color = piping_color();
            }
        }
        let cut =
            |p: V3| (p.z > 0.0 && p.y < 0.535 && p.x.abs() < edge(p.y) + 0.0002) || p.y < 0.1965;
        let all = std::mem::take(&mut out.tris);
        for tri in all.chunks_exact(3) {
            if !tri.iter().all(|&i| cut(out.points[i as usize])) {
                out.tris.extend_from_slice(tri);
            }
        }
        let mut inside = out.clone();
        for tri in inside.tris.chunks_exact_mut(3) {
            tri.swap(1, 2);
        }
        for p in &mut inside.points {
            p.x *= 0.975;
            p.z *= 0.975;
        }
        inside.colors.fill(cloth * 0.74);
        let out = self.shaded(out, |p| {
            (1.05 - 0.15 * smooth(0.055, 0.125, p.x.abs())) * self.drape(p, 0.60, 0.40, 0.09)
        });
        self.sew_fabric(out);
        self.attach(inside, self.chest, MaterialKind::Inner, None);
        for s in [-1.0f32, 1.0] {
            self.ink(
                &pts![
                    (s * 5.0, 530),
                    (s * (5.0 + gap * 330.0), 420),
                    (s * (3.0 + gap * 1000.0), 214)
                ],
                0.0016,
                cloth * 0.5,
                0.0016,
                true,
            );
        }
    }

    /// A collar standing round the neck, open in front.
    fn standing(&mut self, cloth: V3, lining: V3, tall: f32, flare: f32, open: f32) {
        self.thick = true;
        self.sew_fabric(leaf(
            64,
            12,
            0.004,
            false,
            |_, v| cloth * (0.92 + 0.14 * v),
            lining,
            |u, v| {
                let a = mix(open, TAU - open, u);
                let back = 0.5 - 0.5 * a.cos();
                let r = mix(0.052, 0.052 + flare, v * v);
                Vec3::new(
                    a.sin() * r,
                    0.712 + tall * v * (0.72 + 0.28 * back),
                    a.cos() * r * 0.96 - 0.004 - 0.010 * back * v,
                )
            },
        ));
        self.thick = false;
    }

    fn lapels(&mut self, cloth: V3, low: f32, wide: f32) {
        for s in [-1.0f32, 1.0] {
            self.patch(
                &flip(s, &pts![(36, 748), (31, 700), (2, low)]),
                &flip(s, &pts![(58, 742), (wide, 684), (12, low - 14.0)]),
                0.0060,
                cloth,
            );
            self.ink(
                &flip(s, &pts![(wide - 2.0, 688), (62, 692), (66, 712)]),
                0.0011,
                cloth * 0.45,
                0.0080,
                true,
            );
        }
    }

    fn belt(&mut self, y: f32, tone: V3, metal: V3, tilt: f32) {
        let lift = 0.0060;
        for front in [true, false] {
            self.patch_full(
                &pts![
                    (-140, y + 13.0 + tilt),
                    (0, y + 10.0),
                    (140, y + 13.0 - tilt)
                ],
                &pts![(-140, y - 8.0 + tilt), (0, y - 11.0), (140, y - 8.0 - tilt)],
                lift,
                tone,
                front,
                1.0,
                6,
            );
        }
        self.patch_full(
            &pts![(-12, y + 14.0), (-12, y - 15.0)],
            &pts![(12, y + 14.0), (12, y - 15.0)],
            lift + 0.0026,
            metal,
            true,
            1.0,
            16,
        );
        self.patch_full(
            &pts![(-7, y + 8.0), (-7, y - 9.0)],
            &pts![(7, y + 8.0), (7, y - 9.0)],
            lift + 0.0050,
            tone * 0.8,
            true,
            0.0,
            16,
        );
    }

    pub(crate) fn dress_coat(&mut self) {
        match self.style.top {
            Top::Slipped => self.dress_slipped(),
            Top::Officer => self.dress_officer(),
            Top::Caped => self.dress_caped(),
            Top::Longcoat => self.dress_longcoat(),
            _ => {}
        }
    }

    /// A blazer over a shirt and loosened tie, and a long coat slipping off his shoulders.
    fn dress_slipped(&mut self) {
        let cloth = self.tint.cloth;
        let jacket = jacket_color();
        let shirt = rgb(128.0, 126.0, 128.0);
        self.open_coat(cloth, 0.052, 0.055);
        self.patch_full(
            &pts![(-78, 742), (-92, 690), (-84, 600), (-74, 520)],
            &pts![(78, 742), (92, 690), (84, 600), (74, 520)],
            0.0014,
            jacket,
            true,
            0.8,
            16,
        );
        self.patch_full(
            &pts![(-36, 748), (-34, 680), (-42, 590), (-46, 512)],
            &pts![(36, 748), (34, 680), (42, 590), (46, 512)],
            0.0036,
            shirt,
            true,
            1.0,
            16,
        );
        self.ink(
            &pts![(-46, 512), (-18, 494), (0, 518), (18, 494), (46, 512)],
            0.0013,
            ink_color(),
            0.0052,
            true,
        );
        self.patch_full(
            &pts![(-22, 752), (-14, 716), (-1, 700)],
            &pts![(22, 752), (14, 716), (1, 700)],
            0.0052,
            throat_skin(),
            true,
            0.6,
            16,
        );
        for s in [-1.0f32, 1.0] {
            self.patch(
                &flip(s, &pts![(22, 754), (18, 726), (7, 704)]),
                &flip(s, &pts![(42, 746), (44, 712), (28, 692)]),
                0.0074,
                shirt * 1.10,
            );
        }
        self.loose_fn = Some(self.hang(690.0, 540.0));
        self.patch(
            &pts![(-6, 694), (-9, 630), (-13, 572), (-1, 548)],
            &pts![(8, 694), (11, 630), (15, 572), (3, 548)],
            0.0078,
            rgb(38.0, 36.0, 42.0),
        );
        self.patch(
            &pts![(-10, 712), (-7, 690)],
            &pts![(12, 712), (9, 690)],
            0.0096,
            rgb(48.0, 46.0, 53.0),
        );
        self.loose_fn = None;
        self.lapels(jacket * 1.25, 600.0, 80.0);
        // The coat's collar, fallen to the middle of his back.
        let fallen = self.shaded(
            strand(
                &[
                    Vec3::new(-0.082, 0.500, 0.098),
                    Vec3::new(-0.098, 0.570, 0.082),
                    Vec3::new(-0.114, 0.625, 0.052),
                    Vec3::new(-0.120, 0.655, 0.000),
                    Vec3::new(-0.092, 0.660, -0.072),
                    Vec3::new(0.0, 0.650, -0.104),
                    Vec3::new(0.092, 0.660, -0.072),
                    Vec3::new(0.120, 0.655, 0.000),
                    Vec3::new(0.114, 0.625, 0.052),
                    Vec3::new(0.098, 0.570, 0.082),
                    Vec3::new(0.082, 0.500, 0.098),
                ],
                &[
                    (0.008, 0.005),
                    (0.018, 0.008),
                    (0.021, 0.010),
                    (0.024, 0.010),
                    (0.021, 0.010),
                    (0.018, 0.008),
                    (0.008, 0.005),
                ],
                cloth * 1.14,
                None,
                80,
                20,
                false,
                |p| Vec3::new(p.x, 0.02, p.z),
            ),
            |p| 0.94 + 0.10 * (p.x * 90.0).sin(),
        );
        self.thick = true;
        self.sew_fabric(fallen);
        self.thick = false;
        for s in [-1.0f32, 1.0] {
            self.patch_full(
                &flip(s, &pts![(76, 392), (78, 372)]),
                &flip(s, &pts![(118, 386), (120, 366)]),
                0.0028,
                cloth * 0.86,
                true,
                0.9,
                16,
            );
        }
    }

    /// Buttoned to the chin, pale edges, a half belt: neat to a fault.
    fn dress_officer(&mut self) {
        let cloth = self.tint.cloth;
        let silver = rgb(196.0, 200.0, 208.0);
        self.open_coat(cloth, 0.030, 0.0);
        self.patch_full(
            &pts![(-62, 730), (-66, 660), (-50, 560), (-46, 470)],
            &pts![(52, 730), (58, 660), (42, 560), (34, 470)],
            0.0034,
            cloth * 1.12,
            true,
            1.0,
            16,
        );
        for s in [-1.0f32, 1.0] {
            self.ink(
                &pts![
                    (s * 57.0 - 5.0, 728),
                    (s * 62.0 - 4.0, 660),
                    (s * 46.0 - 4.0, 560),
                    (s * 40.0 - 6.0, 474)
                ],
                0.0018,
                piping_color(),
                0.0062,
                true,
            );
            for y in [690.0f32, 640.0, 590.0, 540.0] {
                self.button(s * 36.0 - 5.0, y, 0.0056, silver);
            }
        }
        self.standing(cloth * 1.06, rgb(92.0, 108.0, 128.0), 0.046, -0.002, 0.07);
        self.patch_full(
            &pts![(-60, 548), (0, 544), (60, 548)],
            &pts![(-60, 526), (0, 522), (60, 526)],
            0.0050,
            cloth * 0.86,
            false,
            1.0,
            16,
        );
        self.back_seam(&pts![(0, 500), (0, 214)], 0.0012, cloth * 0.5);
        for s in [-1.0f32, 1.0] {
            self.patch_full(
                &flip(s, &pts![(64, 456), (66, 434)]),
                &flip(s, &pts![(110, 450), (112, 428)]),
                0.0030,
                cloth * 0.90,
                true,
                0.9,
                16,
            );
        }
    }

    fn dress_caped(&mut self) {
        let cloth = self.tint.cloth;
        let (leather, steel) = (leather_color(), steel_color());
        self.open_coat(cloth, 0.040, 0.030);
        self.patch_full(
            &pts![(-40, 744), (-52, 680), (-46, 600), (-42, 540)],
            &pts![(40, 744), (52, 680), (46, 600), (42, 540)],
            0.0030,
            rgb(46.0, 42.0, 48.0),
            true,
            1.2,
            16,
        );
        for (k, y) in [690.0f32, 660.0, 630.0, 600.0].into_iter().enumerate() {
            let k = k as f32;
            self.ink(
                &pts![(-44.0 + k, y), (0, y - 8.0), (44.0 - k, y)],
                0.0012,
                rgb(116.0, 112.0, 120.0),
                0.0050,
                true,
            );
            self.button(0.0, y - 8.0, 0.0040, steel);
        }
        for s in [-1.0f32, 1.0] {
            self.ink(
                &flip(s, &pts![(52, 736), (58, 680), (50, 600), (44, 540)]),
                0.0020,
                rgb(122.0, 118.0, 126.0),
                0.0040,
                true,
            );
        }
        self.belt(548.0, leather, steel, 0.0);
        self.belt(508.0, leather * 0.84, steel * 0.9, 9.0);
        self.patch(
            &pts![(56, 498), (56, 446)],
            &pts![(98, 494), (98, 442)],
            0.0084,
            leather * 1.15,
        );
        self.ink(
            &pts![(57, 478), (76, 472), (97, 474)],
            0.0013,
            ink_color(),
            0.0104,
            true,
        );
    }

    fn dress_longcoat(&mut self) {
        let cloth = self.tint.cloth;
        let shirt = rgb(54.0, 60.0, 82.0);
        self.open_coat(cloth, 0.062, 0.0);
        self.patch_full(
            &pts![(-38, 748), (-42, 680), (-38, 600), (-38, 506)],
            &pts![(38, 748), (42, 680), (38, 600), (38, 506)],
            0.0030,
            shirt,
            true,
            1.2,
            16,
        );
        self.ink(
            &pts![(-38, 506), (0, 498), (38, 506)],
            0.0013,
            ink_color(),
            0.0048,
            true,
        );
        self.ink(
            &pts![(0, 690), (1, 600), (0, 506)],
            0.0010,
            shirt * 0.5,
            0.0048,
            true,
        );
        self.patch_full(
            &pts![(-26, 752), (-18, 714), (-1, 676)],
            &pts![(26, 752), (18, 714), (1, 676)],
            0.0046,
            throat_skin(),
            true,
            0.6,
            16,
        );
        for s in [-1.0f32, 1.0] {
            self.patch(
                &flip(s, &pts![(26, 754), (22, 720), (6, 678)]),
                &flip(s, &pts![(44, 744), (46, 706), (26, 672)]),
                0.0070,
                shirt * 1.14,
            );
        }
        for y in [640.0f32, 600.0, 560.0, 525.0] {
            self.button(1.0, y, 0.0036, rgb(150.0, 146.0, 140.0));
        }
        self.lapels(cloth * 1.22, 560.0, 88.0);
        self.standing(cloth * 1.12, cloth * 0.72, 0.052, 0.016, 0.72);
        // A watch chain from lapel to pocket.
        for k in 0..22 {
            let t = k as f32 / 21.0;
            let x = mix(56.0, 104.0, t);
            let y = 640.0 - 80.0 * (t * PI * 0.62).sin() - 6.0 * t;
            let p = self.on(
                x * 0.88,
                (y / 1000.0 + 0.055 + 0.010) * 1025.0,
                0.0070,
                true,
            );
            self.sew_fabric(ball(
                p,
                Vec3::new(0.0030, 0.0030, 0.0022),
                steel_color() * 1.2,
            ));
        }
        self.patch_full(
            &pts![(-140, 545), (0, 541), (140, 545)],
            &pts![(-140, 521), (0, 517), (140, 521)],
            0.0052,
            cloth * 0.80,
            false,
            1.0,
            16,
        );
        self.patch_full(
            &pts![(-12, 548), (-12, 514)],
            &pts![(12, 548), (12, 514)],
            0.0076,
            steel_color() * 0.7,
            false,
            1.0,
            16,
        );
        self.patch_full(
            &pts![(-94, 696), (-60, 642), (0, 628)],
            &pts![(94, 696), (60, 642), (0, 628)],
            0.0024,
            cloth * 0.94,
            false,
            1.0,
            16,
        );
        self.back_seam(&pts![(0, 480), (0, 206)], 0.0014, cloth * 0.5);
        for s in [-1.0f32, 1.0] {
            self.patch_full(
                &flip(s, &pts![(76, 446), (78, 424)]),
                &flip(s, &pts![(122, 440), (124, 418)]),
                0.0030,
                cloth * 0.88,
                true,
                0.9,
                16,
            );
        }
    }

    /// A seam down the back, drawn with the lining, so it goes when the cloth folds up on a chair.
    fn back_seam(&mut self, l: &[(f32, f32)], w: f32, color: V3) {
        self.on_lining = true;
        self.ink(l, w, color, 0.0022, false);
        self.on_lining = false;
    }

    /// Cuffs of the open coats. `a` is the upper arm's node, `b` the forearm's, `at` as in `finish_sleeve`.
    pub(crate) fn finish_coat(
        &mut self,
        s: f32,
        wrist: V3,
        a: usize,
        b: usize,
        at: impl Fn(f32) -> V3,
    ) {
        let (plain, line) = (MaterialKind::Plain, MaterialKind::Line);
        let ring = |body: &mut Self, c: V3, r: (f32, f32), size: (f32, f32), tone: V3, n: usize| {
            let path: Vec<V3> = (0..=20)
                .map(|k| {
                    let q = k as f32 / 20.0 * TAU;
                    c + Vec3::new(q.cos() * r.0, 0.10 * s * q.cos() * r.0, q.sin() * r.1)
                })
                .collect();
            body.attach(
                strand(&path, &[size, size], tone, None, 48, 14, false, |p| p - c),
                n,
                plain,
                Some(line),
            );
        };
        let up = |y: f32| wrist + Vec3::new(0.0, y, 0.0);
        let cloth = self.tint.cloth;
        match self.style.top {
            Top::Slipped => {
                ring(
                    self,
                    at(0.40),
                    (0.0315, 0.0350),
                    (0.0120, 0.0066),
                    cloth * 1.14,
                    a,
                );
                ring(
                    self,
                    up(0.020),
                    (0.0255, 0.0285),
                    (0.0130, 0.0040),
                    cloth * 0.92,
                    b,
                );
            }
            Top::Officer => ring(
                self,
                up(0.026),
                (0.0248, 0.0276),
                (0.0022, 0.0016),
                piping_color(),
                b,
            ),
            Top::Longcoat => ring(
                self,
                up(0.030),
                (0.0258, 0.0286),
                (0.0056, 0.0030),
                cloth * 0.80,
                b,
            ),
            Top::Caped => {
                // Bracers. The plates on both shoulders belong to the cape.
                let (x, z) = (wrist.x - s * 0.004, wrist.z - 0.003);
                self.attach(
                    stack(
                        &[
                            (0.462, 0.0215, 0.0245, 0.0245),
                            (0.466, 0.0250, 0.0285, 0.0285),
                            (0.530, 0.0305, 0.0340, 0.0340),
                            (0.536, 0.0270, 0.0300, 0.0300),
                        ],
                        x,
                        z,
                        leather_color(),
                        5,
                        40,
                    ),
                    b,
                    plain,
                    Some(line),
                );
                for y in [0.482f32, 0.506] {
                    let grow = (y - 0.482) * 0.10;
                    ring(
                        self,
                        Vec3::new(x, y, z),
                        (0.0270 + grow, 0.0305 + grow),
                        (0.0034, 0.0020),
                        leather_color() * 1.5,
                        b,
                    );
                }
            }
            _ => {}
        }
    }

    /// Tall boots with laces or straps, over trousers (`wide` 1) or a bare leg.
    pub(crate) fn boot_shaft(&mut self, s: f32, x: f32, shin: usize, wide: f32) {
        if !matches!(self.style.shoes, Shoes::Laced | Shoes::Strapped) {
            return;
        }
        let (plain, line) = (MaterialKind::Plain, MaterialKind::Line);
        let widen = |p: V3| Vec3::new(x + (p.x - x) * wide, p.y, -0.004 + (p.z + 0.004) * wide);
        let sized = |mut m: Mesh| {
            if wide != 1.0 {
                for p in &mut m.points {
                    *p = widen(*p);
                }
            }
            m
        };
        let laced = self.style.shoes == Shoes::Laced;
        let top = if laced { 0.128f32 } else { 0.182 };
        let c = self.tint.shoe;
        let shaft = self.shaded(
            stack(
                &[
                    (0.040, 0.0330, 0.0370, 0.0360),
                    (0.070, 0.0375, 0.0415, 0.0420),
                    (top - 0.012, 0.0385, 0.0425, 0.0435),
                    (top, 0.0400, 0.0440, 0.0450),
                    (top + 0.001, 0.0330, 0.0370, 0.0380),
                ],
                x,
                -0.004,
                c,
                5,
                44,
            ),
            |p| 1.06 - 0.16 * smooth(0.010, 0.036, (p.x - x).abs()),
        );
        self.attach(sized(shaft), shin, plain, Some(line));
        if laced {
            for k in 0..4 {
                let y = 0.062 + k as f32 * 0.015;
                let lace = [
                    Vec3::new(x - 0.013, y, 0.0365),
                    Vec3::new(x, y + 0.004, 0.0400),
                    Vec3::new(x + 0.013, y, 0.0365),
                ]
                .map(widen);
                self.crease(&lace, 0.0016, rgb(172.0, 150.0, 118.0), shin, None, |_| {
                    Vec3::Z
                });
            }
        } else {
            for y in [0.084f32, 0.122, 0.160] {
                let round: Vec<V3> = (0..=20)
                    .map(|k| {
                        let q = k as f32 / 20.0 * TAU;
                        Vec3::new(x + q.cos() * 0.0368, y, -0.004 + q.sin() * 0.0410)
                    })
                    .collect();
                let strap = strand(
                    &round,
                    &[(0.0050, 0.0026), (0.0050, 0.0026)],
                    c * 0.72,
                    None,
                    48,
                    12,
                    false,
                    |p| Vec3::new(p.x - x, 0.0, p.z),
                );
                self.attach(sized(strap), shin, plain, Some(line));
                let buckle = ball(
                    Vec3::new(x + s * 0.0385, y, 0.004),
                    Vec3::new(0.0030, 0.0062, 0.0062),
                    steel_color(),
                );
                self.attach(sized(buckle), shin, plain, Some(line));
            }
        }
    }

    /// Dark lenses in her glasses, or his.
    pub(crate) fn lenses(&mut self) {
        let seat = |x: f32, y: f32| Vec3::new(x, y, 0.1006 - (x.abs() - 0.018) * 0.52);
        for s in [-1.0f32, 1.0] {
            let mut m = Mesh::default();
            m.points.push(seat(s * 0.043, 0.8500));
            for k in 0..40 {
                let a = k as f32 / 40.0 * TAU;
                m.points.push(seat(
                    s * 0.043 + a.sin() * 0.0250,
                    0.8500 + a.cos() * 0.0215,
                ));
            }
            m.colors = m
                .points
                .iter()
                .map(|p| {
                    rgb(44.0, 34.0, 36.0).lerp(rgb(116.0, 78.0, 60.0), smooth(0.860, 0.828, p.y))
                })
                .collect();
            m.uvs = vec![Vec2::ZERO; m.points.len()];
            for k in 0..40u32 {
                m.tris.extend_from_slice(&[0, 1 + (k + 1) % 40, 1 + k]);
            }
            self.attach(m, self.head, MaterialKind::Plain, None);
            let front = Vec3::new(0.0, 0.0, 0.001);
            self.crease(
                &[
                    seat(s * 0.043 - 0.012, 0.8590) + front,
                    seat(s * 0.043 - 0.006, 0.8620) + front,
                    seat(s * 0.043 + 0.002, 0.8625) + front,
                ],
                0.0012,
                rgb(214.0, 196.0, 184.0),
                self.head,
                None,
                |_| Vec3::Z,
            );
        }
    }

    // MARK: Cape

    /// A cape on two joints of its own: `cape` carries the mantle, collar and plates, `fall` the long part.
    ///
    /// Swift gives these parts materials of their own, so `bind` leaves them alone and they move in one
    /// piece with their joints. Here `Body::bind` must skip parts whose node is `cape` or `fall`.
    pub(crate) fn build_cape(&mut self) {
        if self.style.top != Top::Caped {
            return;
        }
        let own = MaterialKind::Plain;
        let edge = Some(MaterialKind::Line);
        let cape = self.graph.add("cape", Some(self.chest));
        let hung = Vec3::new(0.0, 0.700, -0.030);
        self.set_joint(cape, hung, self.chest);
        self.set_joint(self.fall, hung, cape);
        self.cape = Some(cape);
        let cloth = rgb(48.0, 46.0, 52.0);
        let red = rgb(116.0, 34.0, 46.0);
        self.attach(
            leaf(
                110,
                60,
                0.005,
                true,
                |u, v| {
                    cloth.lerp(rgb(92.0, 34.0, 42.0), 0.75 * smooth(0.80, 1.0, v))
                        * (1.0 + 0.10 * (u * 44.0).sin())
                },
                red,
                |u, v| {
                    let a = mix(0.42 * PI, 1.58 * PI, u);
                    let side = (u - 0.5).abs() * 2.0;
                    let r = mix(0.082, 0.205, v.powf(0.75)) * (1.0 + 0.045 * v * (u * 44.0).sin());
                    let tear = ((u * 23.0 + 0.6).sin().abs() * 0.6 + (u * 51.0).sin().abs() * 0.4)
                        * 0.075
                        * smooth(0.78, 1.0, v);
                    Vec3::new(
                        a.sin() * r * (1.0 + 0.10 * v),
                        0.712 - v * (0.545 - 0.040 * side) + tear,
                        a.cos() * r * 0.82 - 0.010 - 0.030 * v,
                    )
                },
            ),
            self.fall,
            own,
            edge,
        );
        // A short mantle over the shoulders, pinned in front.
        self.attach(
            leaf(
                110,
                26,
                0.005,
                true,
                |u, _| cloth * (1.12 + 0.08 * (u * 60.0).sin()),
                red,
                |u, v| {
                    let a = mix(0.16 * PI, 1.84 * PI, u);
                    let wide = 0.5 - 0.5 * (2.0 * a).cos();
                    let tear = ((u * 31.0).sin().abs() * 0.6 + (u * 67.0).sin().abs() * 0.4)
                        * 0.024
                        * smooth(0.7, 1.0, v);
                    let out = v.powf(0.62);
                    Vec3::new(
                        a.sin() * mix(0.050, 0.152, out),
                        0.735 - 0.095 * v * v - 0.012 * v + 0.004 * wide + tear,
                        a.cos() * mix(0.050, 0.104, out) - 0.006,
                    )
                },
            ),
            cape,
            own,
            edge,
        );
        self.attach(
            leaf(
                64,
                12,
                0.004,
                false,
                |_, v| cloth * (1.05 + 0.2 * v),
                red,
                |u, v| {
                    let a = mix(0.62, TAU - 0.62, u);
                    let back = 0.5 - 0.5 * a.cos();
                    let r = mix(0.050, 0.082, v * v);
                    Vec3::new(
                        a.sin() * r,
                        0.728 + 0.066 * v * (0.75 + 0.25 * back),
                        a.cos() * r * 0.96 - 0.006 - 0.012 * back * v,
                    )
                },
            ),
            cape,
            own,
            edge,
        );
        for s in [-1.0f32, 1.0] {
            for (k, d) in [0.0f32, 0.024, 0.046].into_iter().enumerate() {
                let tone = if k == 1 {
                    rgb(84.0, 82.0, 90.0)
                } else {
                    rgb(98.0, 96.0, 106.0)
                };
                let k = k as f32;
                let mut m = ball(
                    Vec3::ZERO,
                    Vec3::new(0.047 - k * 0.003, 0.021, 0.056 - k * 0.004),
                    tone,
                );
                let lean = Quat::from_axis_angle(Vec3::Z, -s * (0.42 + 0.20 * k));
                let at = Vec3::new(s * (0.116 + d * 0.62), 0.700 - d, 0.0);
                for p in &mut m.points {
                    *p = lean * *p + at;
                }
                self.attach(m, cape, own, edge);
            }
            self.attach(
                ball(
                    Vec3::new(s * 0.040, 0.690, 0.070),
                    Vec3::new(0.010, 0.010, 0.006),
                    steel_color(),
                ),
                cape,
                own,
                edge,
            );
        }
        self.attach(
            strand(
                &[
                    Vec3::new(-0.040, 0.690, 0.074),
                    Vec3::new(0.0, 0.672, 0.090),
                    Vec3::new(0.040, 0.690, 0.074),
                ],
                &[(0.0026, 0.0026), (0.0026, 0.0026)],
                steel_color(),
                None,
                24,
                10,
                false,
                |_| Vec3::Z,
            ),
            cape,
            own,
            edge,
        );
        self.graph.nodes[cape].position.y += 0.034;
    }

    // MARK: Extra locks

    /// Extra locks over a short cut.
    pub(crate) fn loose_ends(&mut self) {
        let c = SKULL;
        if matches!(self.style.hair, Hair::Tousled | Hair::Spiky) {
            // Untidy ends lifting off the outline.
            let up = if self.style.hair == Hair::Spiky {
                0.020f32
            } else {
                0.006
            };
            for i in 0..13usize {
                let a = i as f32 / 13.0 * TAU + 0.3;
                let u = ((i * 5) % 7) as f32 / 7.0;
                let (x, z) = (a.sin(), a.cos());
                let y = 0.900 + 0.062 * u;
                self.lock(
                    &[
                        Vec3::new(x * 0.040, 0.990, c.z + z * 0.040),
                        Vec3::new(x * 0.092, 0.975 + 0.006 * u, c.z + z * 0.086),
                        Vec3::new(x * 0.120, mix(y, 0.965, 0.45), c.z + z * 0.110),
                        Vec3::new(
                            x * (0.140 + 0.012 * u),
                            y + up,
                            c.z + z * (0.128 + 0.010 * u),
                        ),
                    ],
                    &[
                        (0.008, 0.005),
                        (0.015, 0.008),
                        (0.011, 0.007),
                        (0.0005, 0.0005),
                    ],
                    if i % 3 == 0 { 0.25 } else { 0.0 },
                    false,
                );
            }
            for (x, y, h) in [
                (-0.03f32, 1.018f32, 0.046f32),
                (0.026, 1.014, 0.040),
                (0.0, 1.022, -0.03),
            ] {
                self.lock(
                    &[
                        Vec3::new(x * 0.4, 0.992, c.z),
                        Vec3::new(x, 1.006, c.z + 0.012),
                        Vec3::new(x + h * 0.5, y, c.z + 0.004),
                        Vec3::new(x + h, y + up * 0.8, c.z - 0.016),
                    ],
                    &[
                        (0.008, 0.005),
                        (0.013, 0.007),
                        (0.009, 0.006),
                        (0.0005, 0.0005),
                    ],
                    0.0,
                    false,
                );
            }
        }
        if self.style.hair == Hair::ShoulderTail {
            // Long at the front, and a thin tail over one shoulder.
            for s in [-1.0f32, 1.0] {
                self.lock(
                    &[
                        Vec3::new(s * 0.062, 0.958, 0.030),
                        Vec3::new(s * 0.100, 0.915, 0.046),
                        Vec3::new(s * 0.101, 0.865, 0.042),
                        Vec3::new(s * 0.094, if s < 0.0 { 0.792 } else { 0.812 }, 0.050),
                    ],
                    &[
                        (0.008, 0.005),
                        (0.016, 0.009),
                        (0.013, 0.008),
                        (0.0005, 0.0005),
                    ],
                    0.1,
                    false,
                );
            }
            self.attach(
                ball(
                    Vec3::new(0.050, 0.826, -0.084),
                    Vec3::new(0.013, 0.010, 0.013),
                    rgb(60.0, 84.0, 108.0),
                ),
                self.head,
                MaterialKind::Plain,
                Some(MaterialKind::Line),
            );
            for (d, w) in [(0.0f32, 0.013f32), (0.010, 0.010), (-0.009, 0.010)] {
                self.lock(
                    &[
                        Vec3::new(0.048, 0.832, -0.086),
                        Vec3::new(0.090 + d, 0.800, -0.070),
                        Vec3::new(0.122 + d, 0.745, 0.010),
                        Vec3::new(0.108 + d, 0.690, 0.086),
                        Vec3::new(0.098 + d, 0.600 + d * 2.0, 0.104),
                    ],
                    &[
                        (0.008, 0.007),
                        (w, 0.010),
                        (w * 1.1, 0.010),
                        (w * 0.9, 0.008),
                        (0.0005, 0.0005),
                    ],
                    if d == 0.0 { 0.0 } else { 0.15 },
                    false,
                );
            }
        }
    }

    /// Swept up from the hairline and back, with a pale streak and two strands that will not stay.
    pub(crate) fn swept_up(&mut self) {
        let c = SKULL;
        let (ahead, behind, high) = (self.skull_front(), self.skull_back(), self.skull_height());
        let front = |x: f32, y: f32, lift: f32| {
            let u = x / 0.109;
            let v = (y - c.y) / high;
            Vec3::new(
                x,
                y,
                c.z + ahead * (1.0 - u * u - v * v).max(0.05).sqrt() + lift,
            )
        };
        for i in 0..17usize {
            let t = i as f32 / 16.0 - 0.5;
            let side = t.abs() * 2.0;
            let x = t * 0.180;
            let u = ((i * 5) % 7) as f32 / 7.0;
            self.streak = i == 11 || i == 12;
            self.lock(
                &[
                    front(x * 0.96, 0.917 - 0.034 * side * side - 0.008 * u, 0.001),
                    front(
                        x * 1.02 + 0.003,
                        0.946 - 0.024 * side * side,
                        0.014 + 0.005 * u,
                    ),
                    Vec3::new(
                        x * 1.05 + 0.006,
                        c.y + high + 0.006 + 0.008 * u - 0.044 * side * side,
                        c.z + 0.042,
                    ),
                    Vec3::new(
                        x * 1.05 + 0.008,
                        c.y + high + 0.002 - 0.050 * side * side,
                        c.z - 0.036,
                    ),
                    Vec3::new(
                        x * 0.92,
                        0.940 - 0.03 * side + 0.012 * u,
                        c.z - behind * 0.95,
                    ),
                ],
                &[
                    (0.0012, 0.002),
                    (0.0095, 0.008),
                    (0.0125, 0.009),
                    (0.0115, 0.008),
                    (0.0005, 0.0005),
                ],
                if i % 2 == 0 { 0.0 } else { 0.30 },
                false,
            );
        }
        self.streak = false;
        for (a, b, y) in [(-0.020f32, -0.052f32, 0.872f32), (-0.012, -0.026, 0.884)] {
            self.lock(
                &[
                    front(a, 0.950, 0.012),
                    front(mix(a, b, 0.4), 0.932, 0.026),
                    front(mix(a, b, 0.8), 0.905, 0.022),
                    front(b, y, 0.012),
                ],
                &[
                    (0.003, 0.003),
                    (0.0075, 0.005),
                    (0.0055, 0.004),
                    (0.0005, 0.0005),
                ],
                0.0,
                false,
            );
        }
    }
}
