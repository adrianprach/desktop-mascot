use glam::Vec3;

use crate::core::body::{Body, MaterialKind};
use crate::core::mesh::{
    ball, curve, curve_f32, mix, rgb, skin_rings, smooth, strand, Ring, V3,
};
use crate::core::style::{Fringe, Hair, Tied};

pub const SKULL: V3 = Vec3::new(0.0, 0.875, -0.008);

#[derive(Clone, Copy, PartialEq, Eq)]
pub(crate) enum HairView {
    Front,
    Back,
    Left,
    Right,
}

impl Body {
    pub(crate) fn skull_front(&self) -> f32 {
        if self.style.hair == Hair::Original {
            0.108
        } else {
            0.119
        }
    }
    pub(crate) fn skull_back(&self) -> f32 {
        if self.style.hair == Hair::Original {
            0.121
        } else {
            0.108
        }
    }
    pub(crate) fn skull_height(&self) -> f32 {
        if self.style.hair == Hair::Original {
            0.122
        } else {
            0.130
        }
    }
    pub(crate) fn hair_out(p: V3) -> V3 {
        Vec3::new(p.x, (p.y - 0.90).max(0.0) * 1.2, p.z + 0.008)
    }
    pub(crate) fn narrow(y: f32) -> f32 {
        1.0 - 0.17 * smooth(0.96, 0.87, y)
    }

    pub fn build_hair(&mut self) {
        self.build_cap();
        if !self.style.hair.designed() || self.style.tie() != Tied::Original {
            self.build_salon();
            self.coat.clear();
            return;
        }
        match self.style.hair {
            Hair::Original => self.long_messy(),
            Hair::Blazer => self.long_shag(),
            Hair::Buns => self.space_buns(),
            Hair::Bob => self.choppy_bob(),
            Hair::Ponytail => self.side_ponytail(),
            _ => {}
        }
        self.coat.clear();
    }

    fn build_cap(&mut self) {
        let c = SKULL;
        let front = self.skull_front();
        let back = self.skull_back();
        let sh = self.skull_height();
        let tied = self.style.gathered();
        let neat = self.style.hair != Hair::Original || tied || self.style.fringe == Fringe::Back;
        let count = if neat { 120usize } else { 40usize };
        let mut rings = Vec::with_capacity(count + 1);
        for i in 0..=count {
            let a = i as f32 / count as f32 * std::f32::consts::PI;
            let s = a.sin().max(0.004);
            rings.push(Ring {
                c: c + Vec3::new(0.0, -a.cos() * sh, 0.0),
                side: Vec3::X,
                out: Vec3::Z,
                w: 0.109 * s,
                front: front * s,
                back: back * s,
                color: self.tint.hair,
            });
        }
        let mut cap = skin_rings(&rings, if neat { 240 } else { 96 }, |_, _| 1.0);
        let cropped = self.style.hair.cropped();
        let hairline = |p: V3| {
            let turn = p.x.atan2(p.z).abs();
            0.925
                - 0.058 * smooth(0.95, 1.35, turn)
                - 0.056 * smooth(1.97, 2.08, turn)
                - if cropped { 0.016 } else { 0.030 } * smooth(2.10, 2.75, turn)
        };
        let open = |p: V3| {
            if neat {
                p.y < hairline(p)
            } else {
                p.y < 0.79
                    || (p.z > 0.058 && p.y < 0.925)
                    || (p.z > -0.034 && p.y < if p.z > 0.006 { 0.872 } else { 0.858 })
            }
        };
        let all = std::mem::take(&mut cap.tris);
        for tri in all.chunks_exact(3) {
            let gone = open(cap.points[tri[0] as usize])
                && open(cap.points[tri[1] as usize])
                && open(cap.points[tri[2] as usize]);
            if !gone {
                cap.tris.extend_from_slice(tri);
            }
        }
        if neat {
            for p in &mut cap.points {
                if open(*p) {
                    p.y = hairline(*p);
                }
            }
        }
        if tied || cropped {
            let k = if self.style.hair == Hair::Original {
                0.40
            } else if cropped && !tied {
                0.46
            } else {
                0.66
            };
            for i in 0..cap.points.len() {
                let p = cap.points[i];
                if p.z < 0.0 {
                    cap.points[i].z = p.z * (1.0 - k * smooth(0.872, 0.785, p.y));
                }
                let col = cap.colors[i];
                cap.colors[i] =
                    col + (self.tint.hair_dark - col) * 0.42 * smooth(0.870, 0.852, p.y);
            }
        }
        if self.style.hair == Hair::Ponytail {
            let roots = rgb(92.0, 82.0, 72.0);
            for i in 0..cap.points.len() {
                let p = cap.points[i];
                let col = cap.colors[i];
                cap.colors[i] =
                    col + (roots - col) * smooth(0.972, 0.994, p.y + p.x.abs() * -0.10) * 0.8;
            }
        }
        for p in &mut cap.points {
            p.x *= Self::narrow(p.y);
        }
        self.coat.push(cap.clone());
        self.attach(cap, self.head, MaterialKind::Hair, Some(MaterialKind::HairLine));
    }

    pub(crate) fn hair_group(&self, tip: V3) -> usize {
        if let Some(sw) = self.swings {
            return sw;
        }
        if self.style.hair == Hair::Ponytail && tip.x > 0.10 && tip.z < -0.06 {
            return 7;
        }
        if tip.y > 0.83 && tip.z > 0.03 {
            return 1;
        }
        if tip.z > -0.01 {
            return if tip.x < 0.0 { 2 } else { 3 };
        }
        if tip.x.abs() < 0.045 {
            5
        } else if tip.x < 0.0 {
            4
        } else {
            6
        }
    }

    pub(crate) fn lock(&mut self, path: &[V3], sizes: &[(f32, f32)], dark: f32, blunt: bool) {
        if self.style.headwear.covers() && path.last().unwrap().y > 0.955 {
            return;
        }
        let base = if self.streak {
            Vec3::new(196.0, 196.0, 204.0) / 255.0
        } else {
            self.tint.hair + (self.tint.hair_dark - self.tint.hair) * dark
        };
        let mut path: Vec<V3> = path
            .iter()
            .map(|&p| Vec3::new(p.x * Self::narrow(p.y), p.y, p.z))
            .collect();
        let mut sizes = sizes.to_vec();
        if self.texture.0 > 0.0 {
            let start =
                path[0].x * 90.0 + path.last().unwrap().x * 40.0 + path.last().unwrap().z * 25.0;
            let from = path.clone();
            let ws: Vec<f32> = sizes.iter().map(|s| s.0).collect();
            let hs: Vec<f32> = sizes.iter().map(|s| s.1).collect();
            let n = 22usize;
            path = (0..=n)
                .map(|k| {
                    let t = k as f32 / n as f32;
                    let p = curve(&from, t);
                    let fall = smooth(0.93, 0.80, p.y);
                    let a =
                        (from[0].y - p.y) * std::f32::consts::TAU * self.texture.1 / 0.30 + start;
                    p + Vec3::new(a.sin(), 0.0, 0.7 * a.cos()) * self.texture.0 * fall
                })
                .collect();
            sizes = (0..=n)
                .map(|k| {
                    let t = k as f32 / n as f32;
                    (curve_f32(&ws, t).max(0.0005), curve_f32(&hs, t).max(0.0005))
                })
                .collect();
        }
        let grp = self.hair_group(*path.last().unwrap()) as f32;
        let tip_col = base + (self.tint.light - self.tint.hair) * 0.42;
        let steps = if self.texture.0 > 0.0 { 64 } else { 48 };
        let m = strand(
            &path,
            &sizes,
            base,
            Some(tip_col),
            steps,
            28,
            !blunt,
            Self::hair_out,
        )
        .swinging(|_| grp);
        self.coat.push(m.clone());
        self.attach(m, self.head, MaterialKind::Hair, Some(MaterialKind::HairLine));
    }

    pub(crate) fn on_skull(&self, x: f32, y: f32, lift: f32) -> V3 {
        let c = SKULL;
        let u = x / 0.109;
        let v = (y - c.y) / self.skull_height();
        Vec3::new(
            x,
            y,
            c.z + self.skull_front() * (1.0 - u * u - v * v).max(0.10).sqrt() + lift,
        )
    }

    pub(crate) fn traced(&self, x: f32, y: f32, lift: f32) -> V3 {
        let v = 0.789 + (y - 826.0) / 820.0;
        self.on_skull(x / 820.0 / Self::narrow(v), v, lift)
    }

    pub(crate) fn bangs(&mut self, fringe: &[([(f32, f32); 4], f32, f32)], clear: f32, blunt: bool) {
        for &(pts, width, lift) in fringe {
            let p0 = self.traced(pts[0].0, pts[0].1, -0.014);
            let p1 = self.traced(pts[1].0, pts[1].1, lift * 0.6 + clear * 0.6);
            let p2 = self.traced(pts[2].0, pts[2].1, 0.002 + lift + clear * 0.5);
            let p3 = self.traced(pts[3].0, pts[3].1, 0.003 + lift * 0.5 + clear);
            let end = if blunt {
                (width * 0.72, 0.004)
            } else {
                (0.0005, 0.0005)
            };
            self.lock(
                &[p0, p1, p2, p3],
                &[
                    (0.008, 0.004),
                    (width * 0.95, 0.007),
                    (width * 0.8, 0.007),
                    end,
                ],
                0.0,
                blunt,
            );
        }
    }

    pub(crate) fn show_brows(&mut self) {
        let col = self.tint.hair_dark * 0.62;
        for s in [-1.0f32, 1.0f32] {
            let pts = [
                self.traced(s * 18.0, 908.0, 0.018),
                self.traced(s * 29.0, 910.0, 0.018),
                self.traced(s * 40.0, 909.5, 0.0165),
                self.traced(s * 51.0, 907.0, 0.0125),
            ];
            let m = strand(
                &pts,
                &[
                    (0.0004, 0.0004),
                    (0.0013, 0.0005),
                    (0.0011, 0.0005),
                    (0.0003, 0.0003),
                ],
                col,
                None,
                20,
                8,
                false,
                Self::hair_out,
            );
            self.attach(m, self.head, MaterialKind::Hair, None);
        }
    }

    pub(crate) fn stroke(&mut self, points: &[(f32, f32)], width: f32, color: V3, view: HairView) {
        let seen = |p: V3| match view {
            HairView::Front => p,
            HairView::Back => Vec3::new(p.x, p.y, -p.z),
            HairView::Right => Vec3::new(p.z, p.y, p.x),
            HairView::Left => Vec3::new(p.z, p.y, -p.x),
        };
        let placed = |p: V3| match view {
            HairView::Front => p,
            HairView::Back => Vec3::new(p.x, p.y, -p.z),
            HairView::Right => Vec3::new(p.z, p.y, p.x),
            HairView::Left => Vec3::new(-p.z, p.y, p.x),
        };
        let path: Vec<V3> = points
            .iter()
            .map(|&(x, y)| Vec3::new(x / 820.0, 0.789 + (y - 826.0) / 820.0, 0.0))
            .collect();
        let n = 9usize;
        let mut spots: Vec<V3> = (0..=n).map(|k| curve(&path, k as f32 / n as f32)).collect();
        let mut low = spots[0];
        let mut high = spots[0];
        for &p in &spots {
            low = low.min(p);
            high = high.max(p);
        }
        let mut depth = vec![-1.0f32; n + 1];
        let mut under = vec![0.0f32; n + 1];
        for m in &self.coat {
            for tri in m.tris.chunks_exact(3) {
                let a = seen(m.points[tri[0] as usize]);
                let b = seen(m.points[tri[1] as usize]);
                let c = seen(m.points[tri[2] as usize]);
                if a.x.min(b.x).min(c.x) > high.x
                    || a.x.max(b.x).max(c.x) < low.x
                    || a.y.min(b.y).min(c.y) > high.y
                    || a.y.max(b.y).max(c.y) < low.y
                {
                    continue;
                }
                let area = (b.x - a.x) * (c.y - a.y) - (c.x - a.x) * (b.y - a.y);
                if area.abs() < 1e-12 {
                    continue;
                }
                for (k, &p) in spots.iter().enumerate() {
                    let u = ((p.x - a.x) * (c.y - a.y) - (c.x - a.x) * (p.y - a.y)) / area;
                    let v = ((b.x - a.x) * (p.y - a.y) - (p.x - a.x) * (b.y - a.y)) / area;
                    if u >= 0.0 && v >= 0.0 && u + v <= 1.0 {
                        let z = a.z + (b.z - a.z) * u + (c.z - a.z) * v;
                        if z > depth[k] {
                            depth[k] = z;
                            under[k] = m.uvs[tri[0] as usize].y;
                        }
                    }
                }
            }
        }
        if depth.iter().any(|&d| d < 0.0) {
            return;
        }
        for k in 0..=n {
            let prev = if k > 0 { depth[k - 1] } else { depth[k] };
            let next = if k < n { depth[k + 1] } else { depth[k] };
            spots[k].z = depth[k].max((prev + next) * 0.5) + 0.0005;
        }
        let placed_spots: Vec<V3> = spots.iter().copied().map(placed).collect();
        let out_fn = |p: V3| match view {
            HairView::Front => Self::hair_out(p),
            _ => Vec3::new(p.x, 0.0, p.z),
        };
        let m = strand(
            &placed_spots,
            &[
                (0.0002, 0.0003),
                (width, 0.0005),
                (width * 0.9, 0.0005),
                (0.0002, 0.0003),
            ],
            color,
            None,
            20,
            6,
            false,
            out_fn,
        )
        .swinging(|p| {
            let mut best = 0;
            let mut best_d = f32::INFINITY;
            for (k, &sp) in placed_spots.iter().enumerate() {
                let d = sp.distance_squared(p);
                if d < best_d {
                    best_d = d;
                    best = k;
                }
            }
            under[best]
        });
        self.attach(m, self.head, MaterialKind::Hair, None);
    }

    pub(crate) fn hairs(&mut self, list: &[(&[V3], f32)]) {
        for &(path, w) in list {
            let scaled: Vec<V3> = path
                .iter()
                .map(|&p| Vec3::new(p.x * Self::narrow(p.y), p.y, p.z))
                .collect();
            let g = self.hair_group(*scaled.last().unwrap()) as f32;
            let m = strand(
                &scaled,
                &[(0.0004, 0.0004), (w, w), (w * 0.8, w * 0.8), (0.0003, 0.0003)],
                self.tint.hair_dark,
                None,
                28,
                8,
                false,
                Self::hair_out,
            )
            .swinging(|_| g);
            self.attach(m, self.head, MaterialKind::Hair, None);
        }
    }

    pub(crate) fn flecks(&mut self) {
        let light = self.tint.light;
        let items = [
            (-77.0f32, 953.0f32, 9.0f32, -3.0f32, 1.2f32),
            (-74.0, 951.0, 10.0, -3.0, 1.3),
            (-71.0, 950.0, 7.0, -2.0, 1.0),
            (-64.5, 948.0, 13.0, -4.0, 1.3),
            (-61.5, 951.0, 12.0, -3.0, 1.5),
            (-58.5, 950.0, 8.0, -2.0, 1.1),
            (-49.5, 945.0, 2.5, 0.0, 0.9),
            (-14.5, 943.5, 12.0, 4.0, 1.4),
            (-10.5, 944.5, 6.0, 2.0, 1.0),
            (-3.5, 941.5, 9.0, 4.0, 1.2),
            (25.5, 944.5, 8.0, 3.0, 1.4),
            (45.0, 947.5, 3.0, 0.0, 0.9),
            (50.0, 951.0, 9.0, 3.0, 1.1),
            (52.5, 951.5, 14.0, 4.0, 1.6),
            (56.0, 948.5, 10.0, 4.0, 1.4),
            (66.0, 953.0, 8.0, 3.0, 1.2),
            (69.5, 952.0, 13.0, 4.0, 1.5),
            (73.0, 948.0, 9.0, 4.0, 1.2),
            (-70.0, 833.0, 10.0, 0.0, 1.1),
            (-67.5, 829.0, 14.0, 0.0, 1.3),
            (-65.0, 826.0, 8.0, 0.0, 1.0),
            (63.0, 840.0, 9.0, 0.0, 1.0),
            (65.5, 836.0, 14.0, 0.0, 1.3),
            (68.0, 831.0, 9.0, 0.0, 1.0),
        ];
        for (x, y, long, lean, w) in items {
            if x.abs() > 60.0 && (y > 900.0 || self.style.hair != Hair::Original) {
                continue;
            }
            self.stroke(
                &[
                    (x - lean * 0.5, y + long * 0.5),
                    (x, y),
                    (x + lean * 0.5, y - long * 0.5),
                ],
                w / 850.0,
                light,
                HairView::Front,
            );
        }
        if self.style.hair == Hair::Original {
            return;
        }
        for view in [HairView::Right, HairView::Left] {
            for (x, y, long) in [
                (4.0f32, 940.0f32, 10.0f32),
                (-2.0, 938.0, 15.0),
                (-8.0, 941.0, 9.0),
                (-52.0, 938.0, 12.0),
                (-58.0, 936.0, 16.0),
                (-64.0, 933.0, 9.0),
            ] {
                self.mark(
                    &[
                        (x + 1.0, y + long * 0.5),
                        (x, y),
                        (x - 3.0, y - long * 0.5),
                    ],
                    0.0015,
                    Some(light),
                    view,
                );
            }
        }
    }

    fn original_fringe(&mut self) {
        let fringe = [
            ([(-40.0, 972.0), (-74.0, 936.0), (-84.0, 905.0), (-90.0, 866.0)], 0.016, 0.000),
            ([(-34.0, 974.0), (-62.0, 938.0), (-69.0, 902.0), (-62.0, 862.0)], 0.018, 0.003),
            ([(-30.0, 975.0), (-52.0, 940.0), (-57.0, 912.0), (-56.0, 884.0)], 0.011, 0.005),
            ([(-26.0, 976.0), (-37.0, 946.0), (-39.0, 916.0), (-29.0, 887.0)], 0.0085, 0.006),
            ([(-22.0, 977.0), (-27.0, 948.0), (-25.0, 915.0), (-8.0, 884.0)], 0.0100, 0.008),
            ([(14.0, 976.0), (52.0, 948.0), (78.0, 912.0), (88.0, 872.0)], 0.021, 0.000),
            ([(4.0, 977.0), (36.0, 950.0), (68.0, 919.0), (88.0, 883.0)], 0.019, 0.003),
            ([(-6.0, 978.0), (13.0, 951.0), (38.0, 922.5), (76.0, 886.0)], 0.0170, 0.006),
            ([(-14.0, 978.0), (-10.0, 947.0), (11.0, 916.0), (53.0, 888.0)], 0.0148, 0.008),
        ];
        self.bangs(&fringe, 0.0, false);
        self.show_brows();
    }

    /// The fringe each of the five was drawn with.
    pub(crate) fn own_fringe(&mut self) {
        match self.style.hair {
            Hair::Original => self.original_fringe(),
            Hair::Blazer => {
                self.sheet_bangs(&[
                    ([(-30.0, 972.0), (-72.0, 935.0), (-92.0, 895.0), (-98.0, 838.0)], 0.018, 0.000),
                    ([(30.0, 972.0), (76.0, 935.0), (94.0, 895.0), (98.0, 838.0)], 0.018, 0.000),
                    ([(-26.0, 974.0), (-62.0, 940.0), (-72.0, 900.0), (-68.0, 852.0)], 0.015, 0.003),
                    ([(26.0, 974.0), (66.0, 940.0), (75.0, 900.0), (70.0, 852.0)], 0.015, 0.003),
                    ([(-22.0, 975.0), (-46.0, 948.0), (-54.0, 915.0), (-56.0, 878.0)], 0.010, 0.006),
                    ([(-12.0, 977.0), (-20.0, 950.0), (-21.0, 922.0), (-28.0, 892.0)], 0.011, 0.008),
                    ([(-4.0, 978.0), (-2.0, 950.0), (-3.0, 920.0), (-8.0, 888.0)], 0.011, 0.006),
                    ([(4.0, 978.0), (14.0, 950.0), (17.0, 918.0), (12.0, 884.0)], 0.011, 0.008),
                    ([(12.0, 977.0), (32.0, 950.0), (36.0, 918.0), (30.0, 880.0)], 0.011, 0.006),
                    ([(20.0, 976.0), (50.0, 945.0), (55.0, 912.0), (48.0, 880.0)], 0.011, 0.004),
                ]);
            }
            Hair::Bob => {
                self.sheet_bangs(&[
                    ([(-30.0, 972.0), (-74.0, 935.0), (-92.0, 895.0), (-94.0, 835.0)], 0.018, 0.000),
                    ([(30.0, 972.0), (76.0, 935.0), (94.0, 895.0), (96.0, 835.0)], 0.018, 0.000),
                    ([(-26.0, 974.0), (-60.0, 940.0), (-71.0, 900.0), (-66.0, 848.0)], 0.015, 0.003),
                    ([(24.0, 975.0), (58.0, 945.0), (70.0, 902.0), (68.0, 850.0)], 0.015, 0.003),
                    ([(-20.0, 975.0), (-42.0, 948.0), (-50.0, 910.0), (-56.0, 872.0)], 0.009, 0.006),
                    ([(-14.0, 977.0), (-22.0, 948.0), (-22.0, 905.0), (-14.0, 866.0)], 0.012, 0.007),
                    ([(-6.0, 978.0), (0.0, 948.0), (6.0, 900.0), (16.0, 842.0)], 0.013, 0.009),
                    ([(4.0, 978.0), (24.0, 950.0), (32.0, 905.0), (34.0, 860.0)], 0.013, 0.006),
                    ([(14.0, 977.0), (44.0, 948.0), (54.0, 905.0), (54.0, 862.0)], 0.012, 0.004),
                ]);
            }
            Hair::Buns => {
                self.sheet_bangs(&[
                    ([(-30.0, 972.0), (-70.0, 935.0), (-86.0, 895.0), (-86.0, 846.0)], 0.016, 0.000),
                    ([(30.0, 972.0), (72.0, 935.0), (86.0, 895.0), (86.0, 846.0)], 0.016, 0.000),
                    ([(-26.0, 974.0), (-58.0, 940.0), (-67.0, 900.0), (-60.0, 850.0)], 0.014, 0.003),
                    ([(-12.0, 977.0), (-18.0, 948.0), (-14.0, 900.0), (-4.0, 848.0)], 0.014, 0.008),
                    ([(-2.0, 978.0), (8.0, 948.0), (14.0, 905.0), (24.0, 860.0)], 0.013, 0.006),
                    ([(8.0, 978.0), (30.0, 948.0), (40.0, 910.0), (46.0, 870.0)], 0.012, 0.004),
                    ([(18.0, 976.0), (52.0, 945.0), (64.0, 905.0), (66.0, 858.0)], 0.014, 0.002),
                ]);
            }
            Hair::Ponytail => {
                self.sheet_bangs(&[
                    ([(-30.0, 972.0), (-76.0, 935.0), (-92.0, 892.0), (-98.0, 836.0)], 0.017, 0.000),
                    ([(30.0, 972.0), (72.0, 935.0), (86.0, 895.0), (84.0, 846.0)], 0.015, 0.000),
                    ([(-26.0, 974.0), (-62.0, 940.0), (-73.0, 900.0), (-70.0, 848.0)], 0.014, 0.003),
                    ([(-16.0, 977.0), (-30.0, 948.0), (-36.0, 905.0), (-42.0, 866.0)], 0.010, 0.006),
                    ([(-8.0, 978.0), (-4.0, 948.0), (0.0, 900.0), (12.0, 840.0)], 0.014, 0.009),
                    ([(4.0, 978.0), (22.0, 948.0), (34.0, 905.0), (40.0, 864.0)], 0.013, 0.006),
                    ([(14.0, 977.0), (44.0, 948.0), (60.0, 900.0), (70.0, 854.0)], 0.014, 0.004),
                ]);
            }
            _ => {}
        }
    }

    pub(crate) fn cut_fringe(&mut self, list: &[([(f32, f32); 4], f32, f32)], blunt: bool) {
        let fitted: Vec<([(f32, f32); 4], f32, f32)> = list
            .iter()
            .map(|&(pts, w, lift)| {
                (
                    [
                        Self::fit(pts[0]),
                        Self::fit(pts[1]),
                        Self::fit(pts[2]),
                        Self::fit(pts[3]),
                    ],
                    w,
                    lift,
                )
            })
            .collect();
        let clear = if self.style.hair == Hair::Original {
            0.002
        } else {
            0.013
        };
        self.bangs(&fitted, clear, blunt);
    }

    /// Below a half-up tie, the cut's own lengths.
    pub(crate) fn designed_lengths(&mut self) {
        match self.style.hair {
            Hair::Blazer => self.shag_lengths(),
            Hair::Bob => self.bob_lengths(),
            _ => self.long_lengths(),
        }
    }

    /// Her double cowlick.
    pub(crate) fn tufts(&mut self) {
        self.lock(
            &[
                Vec3::new(-0.026, 0.974, 0.020),
                Vec3::new(-0.066, 0.974, 0.016),
                Vec3::new(-0.094, 0.990, 0.006),
                Vec3::new(-0.104, 1.026, -0.006),
            ],
            &[(0.010, 0.006), (0.014, 0.007), (0.009, 0.006), (0.0005, 0.0005)],
            0.0,
            false,
        );
        self.lock(
            &[
                Vec3::new(-0.050, 0.958, 0.016),
                Vec3::new(-0.092, 0.945, 0.018),
                Vec3::new(-0.118, 0.946, 0.008),
                Vec3::new(-0.146, 0.962, -0.004),
            ],
            &[(0.010, 0.006), (0.013, 0.007), (0.008, 0.005), (0.0005, 0.0005)],
            0.0,
            false,
        );
    }

    fn long_lengths(&mut self) {
        for s in [-1.0f32, 1.0f32] {
            let w = if s < 0.0 { 0.0 } else { 0.006 };
            self.lock(
                &[
                    Vec3::new(s * 0.064, 0.956, 0.022),
                    Vec3::new(s * 0.100, 0.910, 0.032),
                    Vec3::new(s * 0.099, 0.845, 0.024),
                    Vec3::new(s * 0.106, 0.775, 0.036),
                    Vec3::new(s * 0.105, 0.735, 0.054),
                    Vec3::new(s * 0.097, 0.702, 0.070),
                    Vec3::new(s * 0.085, 0.667 + w, 0.078),
                ],
                &[
                    (0.008, 0.005),
                    (0.017, 0.009),
                    (0.015, 0.010),
                    (0.018, 0.011),
                    (0.016, 0.010),
                    (0.010, 0.008),
                    (0.0005, 0.0005),
                ],
                0.35,
                false,
            );
            self.lock(
                &[
                    Vec3::new(s * 0.062, 0.958, 0.030),
                    Vec3::new(s * 0.097, 0.912, 0.040),
                    Vec3::new(s * 0.095, 0.845, 0.032),
                    Vec3::new(s * 0.094, 0.775, 0.050),
                    Vec3::new(s * 0.090, 0.732, 0.072),
                    Vec3::new(s * 0.077, 0.694, 0.086),
                    Vec3::new(s * 0.058, 0.661 - w * 0.5, 0.093),
                ],
                &[
                    (0.008, 0.005),
                    (0.016, 0.009),
                    (0.013, 0.009),
                    (0.015, 0.010),
                    (0.014, 0.010),
                    (0.009, 0.007),
                    (0.0005, 0.0005),
                ],
                0.0,
                false,
            );
            self.lock(
                &[
                    Vec3::new(s * 0.092, 0.850, 0.034),
                    Vec3::new(s * 0.082, 0.780, 0.058),
                    Vec3::new(s * 0.073, 0.727, 0.080),
                    Vec3::new(s * 0.055, 0.681 + w, 0.090),
                ],
                &[(0.006, 0.005), (0.008, 0.007), (0.006, 0.006), (0.0005, 0.0005)],
                0.15,
                false,
            );
            self.lock(
                &[
                    Vec3::new(s * 0.062, 0.955, 0.034),
                    Vec3::new(s * 0.090, 0.915, 0.058),
                    Vec3::new(s * 0.093, 0.880, 0.060),
                    Vec3::new(s * 0.094, 0.838, 0.046),
                ],
                &[(0.008, 0.005), (0.015, 0.008), (0.012, 0.007), (0.0005, 0.0005)],
                0.1,
                false,
            );
            self.lock(
                &[
                    Vec3::new(s * 0.090, 0.925, -0.036),
                    Vec3::new(s * 0.106, 0.860, -0.044),
                    Vec3::new(s * 0.114, 0.785, -0.032),
                    Vec3::new(s * 0.119, 0.710, -0.036),
                    Vec3::new(s * 0.128, 0.640, -0.044),
                    Vec3::new(s * 0.126, 0.590, -0.052),
                    Vec3::new(s * 0.134, 0.545 + w, -0.056),
                ],
                &[
                    (0.010, 0.006),
                    (0.020, 0.010),
                    (0.024, 0.012),
                    (0.026, 0.013),
                    (0.022, 0.012),
                    (0.014, 0.009),
                    (0.0005, 0.0005),
                ],
                0.06,
                false,
            );
            self.lock(
                &[
                    Vec3::new(s * 0.106, 0.850, -0.050),
                    Vec3::new(s * 0.119, 0.775, -0.036),
                    Vec3::new(s * 0.129, 0.690, -0.038),
                    Vec3::new(s * 0.148, 0.640, -0.040),
                    Vec3::new(s * 0.172, 0.590 - w, -0.044),
                ],
                &[
                    (0.008, 0.006),
                    (0.014, 0.009),
                    (0.015, 0.009),
                    (0.011, 0.007),
                    (0.0005, 0.0005),
                ],
                0.0,
                false,
            );
        }

        for s in [-1.0f32, 1.0f32] {
            for layer in 0..2usize {
                let count = if layer == 0 { 5usize } else { 7usize };
                for i in 0..count {
                    let u = i as f32 / (count - 1) as f32;
                    let a = 0.10 + u * 1.17;
                    let k = if layer == 0 { 0.93 } else { 1.0 };
                    let jag = ((i * 5 + layer * 3 + if s > 0.0 { 2 } else { 0 }) % 7) as f32
                        / 7.0
                        - 0.5;
                    let sx = s * a.sin() * k;
                    let sz = -a.cos() * k;
                    let nape =
                        Vec3::new(s * (0.040 + 0.079 * u), 0.762 - 0.012 * u, -0.104 + 0.080 * u);
                    let fall = Vec3::new(
                        s * (0.096 + 0.044 * u),
                        0.672 - 0.020 * u + jag * 0.01,
                        -0.112 + 0.098 * u,
                    );
                    let tip = Vec3::new(
                        s * (0.122 + 0.036 * u + jag * 0.030),
                        0.590 - 0.030 * (1.0 - (2.0 * u - 1.0).abs()) + jag * 0.045,
                        -0.122 + 0.118 * u + jag * 0.012,
                    );
                    let tuck = if layer == 0 {
                        Vec3::new(-s * 0.010, 0.012, 0.020)
                    } else {
                        Vec3::ZERO
                    };
                    self.lock(
                        &[
                            Vec3::new(sx * 0.050, 0.964, sz * 0.055 - 0.008),
                            Vec3::new(sx * 0.099, 0.916, sz * 0.110 - 0.008),
                            Vec3::new(sx * 0.116, 0.840, sz * 0.120 - 0.006),
                            nape + tuck,
                            fall + tuck,
                            tip + tuck,
                        ],
                        &[
                            (0.008, 0.005),
                            (0.026, 0.009),
                            (0.030, 0.012),
                            (0.024, 0.011),
                            (0.018, 0.010),
                            (0.0005, 0.0005),
                        ],
                        if layer == 0 { 0.9 } else { jag.max(0.0) * 0.3 },
                        false,
                    );
                }
            }
        }
    }

    fn long_messy(&mut self) {
        self.fringe();
        self.long_lengths();
        let loose_hairs = [
            (
                [
                    Vec3::new(-0.098, 0.918, 0.022),
                    Vec3::new(-0.122, 0.890, 0.024),
                    Vec3::new(-0.133, 0.846, 0.024),
                    Vec3::new(-0.133, 0.800, 0.022),
                ],
                0.0017f32,
            ),
            (
                [
                    Vec3::new(-0.112, 0.850, 0.000),
                    Vec3::new(-0.119, 0.790, 0.006),
                    Vec3::new(-0.123, 0.740, 0.004),
                    Vec3::new(-0.114, 0.700, 0.000),
                ],
                0.0018,
            ),
            (
                [
                    Vec3::new(0.112, 0.856, 0.000),
                    Vec3::new(0.119, 0.795, 0.006),
                    Vec3::new(0.124, 0.745, 0.004),
                    Vec3::new(0.118, 0.700, 0.000),
                ],
                0.0018,
            ),
            (
                [
                    Vec3::new(0.116, 0.800, -0.040),
                    Vec3::new(0.138, 0.730, -0.046),
                    Vec3::new(0.140, 0.670, -0.052),
                    Vec3::new(0.154, 0.620, -0.060),
                ],
                0.0016,
            ),
            (
                [
                    Vec3::new(-0.020, 0.900, -0.128),
                    Vec3::new(-0.030, 0.820, -0.142),
                    Vec3::new(-0.052, 0.750, -0.140),
                    Vec3::new(-0.074, 0.690, -0.138),
                ],
                0.0015,
            ),
        ];
        for (pts, w) in loose_hairs {
            let scaled: Vec<V3> = pts
                .iter()
                .map(|&p| Vec3::new(p.x * Self::narrow(p.y), p.y, p.z))
                .collect();
            let g = self.hair_group(*scaled.last().unwrap()) as f32;
            let m = strand(
                &scaled,
                &[(0.0004, 0.0004), (w, w), (w * 0.8, w * 0.8), (0.0003, 0.0003)],
                self.tint.hair_dark,
                None,
                28,
                8,
                false,
                Self::hair_out,
            )
            .swinging(|_| g);
            self.attach(m, self.head, MaterialKind::Hair, None);
        }

        let pen = self.tint.hair_dark * 0.60;
        let strokes: &[(&[(f32, f32)], f32)] = &[
            (&[(-5.0, 971.0), (3.0, 945.0), (14.0, 927.0), (26.0, 910.0)], 0.0011),
            (&[(39.0, 975.0), (51.0, 966.0), (65.0, 945.0), (73.0, 921.0), (73.0, 904.0)], 0.0014),
            (&[(33.0, 942.0), (39.0, 926.0), (47.0, 911.0)], 0.0012),
            (&[(11.0, 937.0), (18.0, 921.0), (29.0, 907.0)], 0.0010),
            (&[(54.0, 934.0), (61.0, 921.0), (68.0, 908.0)], 0.0009),
            (&[(-58.0, 962.0), (-69.0, 941.0), (-74.0, 916.0)], 0.0011),
            (&[(-49.0, 938.0), (-51.0, 921.0), (-48.0, 904.0)], 0.0011),
            (&[(-22.0, 995.0), (-33.0, 993.5), (-41.0, 994.0)], 0.0010),
            (&[(66.0, 880.0), (70.0, 840.0), (70.0, 792.0)], 0.0010),
            (&[(57.0, 862.0), (60.0, 812.0), (56.0, 762.0)], 0.0009),
            (&[(-65.0, 876.0), (-71.0, 838.0), (-72.0, 790.0)], 0.0010),
            (&[(-56.0, 858.0), (-60.0, 808.0), (-55.0, 760.0)], 0.0009),
        ];
        for &(pts, w) in strokes {
            self.stroke(pts, w, pen, HairView::Front);
        }
        self.stroke(
            &[(-24.0, 979.0), (-19.0, 985.0), (-12.0, 989.0)],
            0.0022,
            self.tint.hair_dark,
            HairView::Front,
        );
        self.flecks();
        if self.style.tufts {
            self.tufts();
        }
    }

    // MARK: From the sheet

    fn fit(p: (f32, f32)) -> (f32, f32) {
        (p.0 * 0.79, 1000.0 - 0.79 * (1000.0 - p.1))
    }

    fn at(x: f32, y: f32, z: f32) -> V3 {
        let p = Self::fit((x, y));
        let v = 0.789 + (p.1 - 826.0) / 820.0;
        Vec3::new(p.0 / 820.0 / Self::narrow(v), v, z)
    }

    fn sheet_bangs(&mut self, list: &[([(f32, f32); 4], f32, f32)]) {
        let fitted: Vec<([(f32, f32); 4], f32, f32)> = list
            .iter()
            .map(|&(pts, w, lift)| {
                (
                    [
                        Self::fit(pts[0]),
                        Self::fit(pts[1]),
                        Self::fit(pts[2]),
                        Self::fit(pts[3]),
                    ],
                    w,
                    lift,
                )
            })
            .collect();
        self.bangs(&fitted, 0.013, false);
    }

    pub(crate) fn mark(&mut self, p: &[(f32, f32)], w: f32, color: Option<V3>, view: HairView) {
        let fitted: Vec<(f32, f32)> = p.iter().copied().map(Self::fit).collect();
        let col = color.unwrap_or(self.tint.hair_dark * 0.72);
        self.stroke(&fitted, w, col, view);
    }

    /// Locks all the way round the back, from the crown to `bottom`.
    /// `reach` is how far out they sit on the way down and at the tip.
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn curtain(
        &mut self,
        count: usize,
        bottom: f32,
        reach: (f32, f32),
        jag: f32,
        wide: f32,
        dark: f32,
        around: f32,
        seed: usize,
        flat: f32,
    ) {
        for i in 0..count {
            let a = around * (2.0 * i as f32 / (count - 1) as f32 - 1.0);
            let sx = a.sin();
            let sz = -a.cos();
            let j = ((i * 5 + seed * 3) % 7) as f32 / 7.0 - 0.5;
            let end = bottom + jag * j;
            let k = if dark > 0.5 { 0.93 } else { 1.0 };
            self.lock(
                &[
                    Vec3::new(sx * 0.050, 0.964, sz * 0.055 - 0.008),
                    Vec3::new(sx * 0.103 * k, 0.916, sz * 0.100 * k - 0.008),
                    Vec3::new(sx * reach.0 * 0.98, 0.850, sz * reach.0 * flat - 0.006),
                    Vec3::new(
                        sx * reach.0 * 1.04,
                        mix(0.850, end, 0.55),
                        sz * reach.0 * 1.02 * flat - 0.004,
                    ),
                    Vec3::new(sx * reach.1, end, sz * reach.1 * flat * 0.86 - 0.002),
                ],
                &[
                    (0.008, 0.005),
                    (wide * 0.92, 0.009),
                    (wide, 0.012),
                    (wide * 0.72, 0.011),
                    (0.0005, 0.0005),
                ],
                if dark > 0.0 {
                    dark
                } else {
                    j.max(0.0) * 0.35
                },
                false,
            );
        }
    }

    pub(crate) fn crown_marks(&mut self) {
        self.mark(
            &[(-16.0, 984.0), (-40.0, 966.0), (-60.0, 934.0)],
            0.0011,
            None,
            HairView::Front,
        );
        self.mark(
            &[(12.0, 984.0), (42.0, 964.0), (62.0, 930.0)],
            0.0011,
            None,
            HairView::Front,
        );
        self.mark(
            &[(-22.0, 978.0), (-14.0, 986.0), (-4.0, 988.0)],
            0.0016,
            None,
            HairView::Front,
        );
        self.mark(
            &[(8.0, 988.0), (18.0, 984.0), (26.0, 975.0)],
            0.0016,
            None,
            HairView::Front,
        );
    }

    fn shag_lengths(&mut self) {
        self.curtain(8, 0.740, (0.108, 0.098), 0.02, 0.034, 0.9, 0.95, 0, 0.80);
        self.curtain(10, 0.728, (0.120, 0.112), 0.045, 0.030, 0.0, 1.02, 1, 1.0);
        self.curtain(8, 0.790, (0.124, 0.134), 0.045, 0.031, 0.0, 1.02, 2, 0.86);
        for s in [-1.0f32, 1.0f32] {
            let w = if s < 0.0 { 0.0 } else { 8.0 };
            self.lock(
                &[
                    Self::at(s * 78.0, 962.0, 0.026),
                    Self::at(s * 98.0, 905.0, 0.012),
                    Self::at(s * 99.0, 835.0, 0.006),
                    Self::at(s * 72.0, 716.0 + w, 0.026),
                ],
                &[(0.010, 0.005), (0.018, 0.010), (0.017, 0.010), (0.0005, 0.0005)],
                0.0,
                false,
            );
            self.lock(
                &[
                    Self::at(s * 82.0, 925.0, 0.040),
                    Self::at(s * 90.0, 870.0, 0.032),
                    Self::at(s * 88.0, 820.0, 0.032),
                    Self::at(s * 80.0, 792.0 - w, 0.040),
                ],
                &[(0.006, 0.004), (0.011, 0.007), (0.008, 0.006), (0.0005, 0.0005)],
                0.12,
                false,
            );
            self.lock(
                &[
                    Self::at(s * 98.0, 900.0, -0.047),
                    Self::at(s * 108.0, 850.0, -0.056),
                    Self::at(s * 106.0, 790.0, -0.056),
                    Self::at(s * 86.0, 716.0 + w, -0.044),
                ],
                &[(0.010, 0.006), (0.019, 0.011), (0.018, 0.011), (0.0005, 0.0005)],
                0.12,
                false,
            );
            self.lock(
                &[
                    Self::at(s * 98.0, 905.0, -0.050),
                    Self::at(s * 112.0, 868.0, -0.066),
                    Self::at(s * 126.0, 846.0, -0.098),
                    Self::at(s * 148.0, 844.0 - w, -0.140),
                ],
                &[(0.008, 0.005), (0.013, 0.009), (0.009, 0.007), (0.0005, 0.0005)],
                0.0,
                false,
            );
            self.lock(
                &[
                    Self::at(s * 104.0, 850.0, -0.052),
                    Self::at(s * 114.0, 800.0, -0.062),
                    Self::at(s * 119.0, 768.0, -0.082),
                    Self::at(s * 136.0, 752.0 + w, -0.116),
                ],
                &[(0.008, 0.005), (0.016, 0.010), (0.011, 0.008), (0.0005, 0.0005)],
                0.12,
                false,
            );
        }
        self.lock(
            &[
                Self::at(-66.0, 955.0, 0.070),
                Self::at(-104.0, 942.0, 0.098),
                Self::at(-128.0, 942.0, 0.124),
                Self::at(-152.0, 955.0, 0.150),
            ],
            &[(0.006, 0.004), (0.009, 0.005), (0.005, 0.004), (0.0005, 0.0005)],
            0.0,
            false,
        );
    }

    fn long_shag(&mut self) {
        self.fringe();
        self.shag_lengths();
        self.crown_marks();
        self.flecks();
        for x in [-70.0f32, -35.0, 0.0, 35.0, 70.0] {
            self.mark(
                &[(x * 0.6, 960.0), (x, 900.0), (x * 1.05, 830.0)],
                0.0011,
                None,
                HairView::Back,
            );
        }
        self.loose_sides(806.0);
    }

    fn bob_lengths(&mut self) {
        for s in [-1.0f32, 1.0f32] {
            for layer in 0..2usize {
                let count = if layer == 0 { 5usize } else { 7usize };
                let k = if layer == 0 { 0.92 } else { 1.0 };
                for i in 0..count {
                    let u = i as f32 / (count - 1) as f32;
                    let a = 0.08 + u * 0.92;
                    let sx = s * a.sin() * k;
                    let sz = -a.cos() * k;
                    let jag = ((i * 5 + layer * 3 + if s > 0.0 { 2 } else { 0 }) % 7) as f32
                        / 7.0
                        - 0.5;
                    let end = (if layer == 0 { 0.782 } else { 0.768 }) + jag * 0.020;
                    self.lock(
                        &[
                            Vec3::new(sx * 0.050, 0.964, sz * 0.055 - 0.008),
                            Vec3::new(sx * 0.103, 0.916, sz * 0.104 - 0.008),
                            Vec3::new(sx * 0.129, 0.856, sz * 0.112 - 0.006),
                            Vec3::new(sx * 0.135, 0.812, sz * 0.107 - 0.004),
                            Vec3::new(
                                sx * (0.122 + jag * 0.012),
                                end,
                                sz * (0.090 + jag * 0.016) - 0.002,
                            ),
                        ],
                        &[
                            (0.008, 0.005),
                            (0.026, 0.009),
                            (0.028, 0.011),
                            (0.020, 0.009),
                            (0.0005, 0.0005),
                        ],
                        if layer == 0 { 0.9 } else { jag.max(0.0) * 0.3 },
                        false,
                    );
                }
            }
        }
        for s in [-1.0f32, 1.0f32] {
            let w = if s < 0.0 { 0.0 } else { 6.0 };
            self.lock(
                &[
                    Self::at(s * 78.0, 962.0, 0.026),
                    Self::at(s * 98.0, 905.0, 0.012),
                    Self::at(s * 99.0, 835.0, 0.006),
                    Self::at(s * 88.0, 752.0 + w, 0.018),
                ],
                &[(0.010, 0.005), (0.018, 0.010), (0.017, 0.010), (0.0005, 0.0005)],
                0.0,
                false,
            );
            self.lock(
                &[
                    Self::at(s * 82.0, 925.0, 0.040),
                    Self::at(s * 90.0, 870.0, 0.032),
                    Self::at(s * 88.0, 820.0, 0.032),
                    Self::at(s * 80.0, 800.0 - w, 0.040),
                ],
                &[(0.006, 0.004), (0.011, 0.007), (0.008, 0.006), (0.0005, 0.0005)],
                0.12,
                false,
            );
            self.lock(
                &[
                    Self::at(s * 98.0, 905.0, -0.050),
                    Self::at(s * 117.0, 850.0, -0.060),
                    Self::at(s * 120.0, 805.0, -0.056),
                    Self::at(s * 106.0, 764.0 + w, -0.036),
                ],
                &[(0.008, 0.006), (0.015, 0.010), (0.012, 0.009), (0.0005, 0.0005)],
                0.12,
                false,
            );
            self.lock(
                &[
                    Self::at(s * 100.0, 905.0, -0.070),
                    Self::at(s * 120.0, 850.0, -0.080),
                    Self::at(s * 124.0, 805.0, -0.080),
                    Self::at(s * 114.0, 756.0 + w, -0.062),
                ],
                &[(0.008, 0.006), (0.014, 0.010), (0.012, 0.009), (0.0005, 0.0005)],
                0.0,
                false,
            );
            self.lock(
                &[
                    Self::at(s * 92.0, 900.0, -0.086),
                    Self::at(s * 108.0, 866.0, -0.106),
                    Self::at(s * 122.0, 842.0, -0.124),
                    Self::at(s * 142.0, 832.0 + w, -0.146),
                ],
                &[(0.004, 0.004), (0.0060, 0.005), (0.0036, 0.003), (0.0005, 0.0005)],
                0.0,
                false,
            );
            self.lock(
                &[
                    Self::at(s * 104.0, 840.0, -0.080),
                    Self::at(s * 116.0, 808.0, -0.098),
                    Self::at(s * 124.0, 786.0, -0.108),
                    Self::at(s * 136.0, 774.0 - w, -0.116),
                ],
                &[(0.005, 0.004), (0.0080, 0.006), (0.0050, 0.004), (0.0005, 0.0005)],
                0.0,
                false,
            );
        }
        self.lock(
            &[
                Self::at(-66.0, 948.0, 0.070),
                Self::at(-104.0, 934.0, 0.098),
                Self::at(-128.0, 932.0, 0.124),
                Self::at(-152.0, 944.0, 0.150),
            ],
            &[(0.006, 0.004), (0.009, 0.005), (0.005, 0.004), (0.0005, 0.0005)],
            0.0,
            false,
        );
        let h0 = [
            Self::at(104.0, 930.0, 0.010),
            Self::at(128.0, 905.0, 0.008),
            Self::at(140.0, 875.0, 0.006),
            Self::at(142.0, 850.0, 0.004),
        ];
        let h1 = [
            Self::at(-104.0, 925.0, 0.010),
            Self::at(-130.0, 895.0, 0.008),
            Self::at(-138.0, 865.0, 0.006),
            Self::at(-136.0, 838.0, 0.004),
        ];
        self.hairs(&[(&h0, 0.0017), (&h1, 0.0017)]);
    }

    fn choppy_bob(&mut self) {
        self.fringe();
        self.bob_lengths();
        self.crown_marks();
        self.flecks();
        let pin = rgb(62.0, 46.0, 48.0);
        for (x, y) in [(84.0f32, 908.0f32), (87.0, 876.0)] {
            for tilt in [1.0f32, -1.0f32] {
                let bar: Vec<V3> = (-2i32..=2)
                    .map(|i| {
                        let f = i as f32 / 2.0;
                        let turn = (x - 32.0) / 62.0 + 0.38 + f * 0.26;
                        let h = Self::at(0.0, y + f * 11.0 * tilt, 0.0).y;
                        Vec3::new(turn.sin() * 0.1130, h, turn.cos() * 0.1200 - 0.004)
                    })
                    .collect();
                let m = strand(
                    &bar,
                    &[(0.0026, 0.0016), (0.0026, 0.0016)],
                    pin,
                    None,
                    12,
                    8,
                    false,
                    Self::hair_out,
                );
                self.attach(m, self.head, MaterialKind::Hair, None);
            }
        }
        for (x, y, long) in [
            (-52.0f32, 826.0f32, 46.0f32),
            (-18.0, 812.0, 34.0),
            (24.0, 830.0, 52.0),
            (62.0, 815.0, 38.0),
        ] {
            self.mark(
                &[(x * 0.94, y + long * 0.5), (x, y), (x * 1.03, y - long * 0.5)],
                0.0011,
                None,
                HairView::Back,
            );
        }
        for view in [HairView::Right, HairView::Left] {
            self.mark(&[(-30.0, 962.0), (-52.0, 915.0), (-58.0, 868.0)], 0.0011, None, view);
            self.mark(&[(-74.0, 850.0), (-80.0, 815.0), (-76.0, 785.0)], 0.0011, None, view);
        }
    }

    /// Long thin locks in front of the ears.
    pub(crate) fn framing(&mut self, tip: f32) {
        for s in [-1.0f32, 1.0f32] {
            let w = if s < 0.0 { 0.0 } else { 8.0 };
            self.lock(
                &[
                    Self::at(s * 76.0, 962.0, 0.026),
                    Self::at(s * 95.0, 905.0, 0.012),
                    Self::at(s * 92.0, 830.0, 0.006),
                    Self::at(s * 78.0, 775.0, 0.014),
                    Self::at(s * 64.0, tip + w, 0.030),
                ],
                &[(0.010, 0.005), (0.018, 0.010), (0.017, 0.010), (0.0005, 0.0005)],
                0.0,
                false,
            );
            self.lock(
                &[
                    Self::at(s * 80.0, 915.0, 0.040),
                    Self::at(s * 87.0, 860.0, 0.032),
                    Self::at(s * 85.0, 800.0, 0.034),
                    Self::at(s * 74.0, tip + 26.0 - w, 0.046),
                ],
                &[(0.006, 0.004), (0.010, 0.007), (0.009, 0.007), (0.0005, 0.0005)],
                0.22,
                false,
            );
        }
    }

    /// The parting and combed lines at the back of tied-up hair.
    pub(crate) fn combed(&mut self, sides: &[f32]) {
        self.mark(
            &[
                (0.0, 985.0),
                (6.0, 962.0),
                (-5.0, 940.0),
                (6.0, 915.0),
                (-5.0, 890.0),
                (4.0, 862.0),
                (-3.0, 835.0),
                (0.0, 805.0),
            ],
            0.0013,
            None,
            HairView::Back,
        );
        for &s in sides {
            for (y0, y1) in [
                (968.0f32, 945.0f32),
                (940.0, 930.0),
                (905.0, 918.0),
                (868.0, 902.0),
                (830.0, 888.0),
            ] {
                self.mark(
                    &[
                        (s * 16.0, y0),
                        (s * 48.0, (y0 + y1) * 0.5 + 4.0),
                        (s * 80.0, y1),
                    ],
                    0.0010,
                    None,
                    HairView::Back,
                );
            }
        }
    }

    /// Lines drawn back toward the ties, as seen from the side.
    pub(crate) fn combed_sides(&mut self, both: bool) {
        let views: &[HairView] = if both {
            &[HairView::Right, HairView::Left]
        } else {
            &[HairView::Left]
        };
        for &view in views {
            for (a, y0, b, y1) in [
                (-6.0f32, 966.0f32, -52.0f32, 948.0f32),
                (-14.0, 928.0, -50.0, 926.0),
                (-16.0, 898.0, -52.0, 908.0),
                (-44.0, 850.0, -66.0, 886.0),
                (-58.0, 830.0, -82.0, 872.0),
            ] {
                self.mark(
                    &[(a, y0), ((a + b) * 0.5, (y0 + y1) * 0.5 + 3.0), (b, y1)],
                    0.0011,
                    None,
                    view,
                );
            }
        }
    }

    /// Strands down the side of loose hair.
    pub(crate) fn loose_sides(&mut self, low: f32) {
        for view in [HairView::Right, HairView::Left] {
            for (x, top) in [(-34.0f32, 968.0f32), (-60.0, 955.0), (-84.0, 930.0)] {
                self.mark(
                    &[(x * 0.7, top), (x, 900.0), (x * 1.05, low + x.abs() * 0.1)],
                    0.0011,
                    None,
                    view,
                );
            }
        }
    }

    fn space_buns(&mut self) {
        self.fringe();
        self.framing(716.0);
        let hair = self.tint.hair;
        let line_col = self.tint.hair_dark * 0.72;
        for s in [-1.0f32, 1.0f32] {
            let c = Vec3::new(s * 0.111, 0.934, -0.087);
            let r = 0.045f32;
            let bun = ball(c, Vec3::new(r, r * 1.04, r), hair);
            self.attach(bun, self.head, MaterialKind::Hair, Some(MaterialKind::Line));
            let axis = Vec3::new(s * 0.72, 0.10, 0.25).normalize();
            let u = axis.cross(Vec3::Y).normalize();
            let v = axis.cross(u);
            for k in 0..7usize {
                let turn = k as f32 / 7.0 * std::f32::consts::TAU;
                let path: Vec<V3> = (0..=8)
                    .map(|i| {
                        let t = i as f32 / 8.0;
                        let tilt = mix(0.25, 1.5, t);
                        let a = turn + t * 1.9;
                        c + (axis * tilt.cos() + (u * a.cos() + v * a.sin()) * tilt.sin())
                            * r
                            * 1.015
                    })
                    .collect();
                let m = strand(
                    &path,
                    &[
                        (0.0003, 0.0003),
                        (0.0012, 0.0006),
                        (0.0010, 0.0006),
                        (0.0003, 0.0003),
                    ],
                    line_col,
                    None,
                    20,
                    6,
                    false,
                    |p| p - c,
                );
                self.attach(m, self.head, MaterialKind::Hair, None);
            }
            let h0 = [
                c + Vec3::new(s * -0.010, 0.030, 0.01),
                c + Vec3::new(s * -0.004, 0.055, 0.01),
                c + Vec3::new(s * -0.022, 0.066, -0.004),
                c + Vec3::new(s * -0.036, 0.068, -0.020),
            ];
            let h1 = [
                c + Vec3::new(s * 0.020, 0.028, -0.01),
                c + Vec3::new(s * 0.042, 0.030, -0.030),
                c + Vec3::new(s * 0.052, 0.012, -0.044),
                c + Vec3::new(s * 0.052, -0.004, -0.044),
            ];
            let h2 = [
                c + Vec3::new(s * 0.010, -0.032, 0.0),
                c + Vec3::new(s * 0.026, -0.044, -0.018),
                c + Vec3::new(s * 0.040, -0.046, -0.034),
                c + Vec3::new(s * 0.054, -0.040, -0.050),
            ];
            let h3 = [
                c + Vec3::new(s * -0.004, -0.032, 0.0),
                c + Vec3::new(s * 0.012, -0.056, -0.006),
                c + Vec3::new(s * 0.016, -0.080, -0.010),
                c + Vec3::new(s * 0.008, -0.104, -0.006),
            ];
            self.hairs(&[(&h0, 0.0022), (&h1, 0.0020), (&h2, 0.0022), (&h3, 0.0024)]);
        }
        self.crown_marks();
        self.flecks();
        self.combed(&[-1.0, 1.0]);
        self.combed_sides(true);
    }

    fn side_ponytail(&mut self) {
        self.fringe();
        self.framing(728.0);
        self.lock(
            &[
                Self::at(-88.0, 900.0, 0.010),
                Self::at(-106.0, 870.0, 0.008),
                Self::at(-120.0, 842.0, 0.006),
                Self::at(-134.0, 816.0, 0.002),
            ],
            &[(0.006, 0.004), (0.010, 0.006), (0.007, 0.005), (0.0005, 0.0005)],
            0.0,
            false,
        );
        self.lock(
            &[
                Self::at(-66.0, 948.0, 0.070),
                Self::at(-104.0, 934.0, 0.098),
                Self::at(-128.0, 932.0, 0.124),
                Self::at(-152.0, 944.0, 0.150),
            ],
            &[(0.006, 0.004), (0.009, 0.005), (0.005, 0.004), (0.0005, 0.0005)],
            0.0,
            false,
        );
        for (dx, dz, top, end, turn, wide, dark) in [
            (-16.0f32, 0.012f32, -8.0f32, 676.0f32, -6.0f32, 0.025f32, 0.55f32),
            (0.0, 0.000, 0.0, 622.0, 26.0, 0.028, 0.0),
            (14.0, -0.010, 4.0, 690.0, 40.0, 0.024, 0.10),
            (-6.0, -0.022, 2.0, 650.0, 10.0, 0.024, 0.30),
            (6.0, 0.016, -4.0, 655.0, 8.0, 0.021, 0.0),
        ] {
            self.lock(
                &[
                    Self::at(102.0, 925.0, -0.068),
                    Self::at(134.0 + dx * 0.4, 946.0 + top, -0.090 + dz),
                    Self::at(152.0 + dx, 900.0 + top, -0.108 + dz),
                    Self::at(136.0 + dx, 825.0, -0.100 + dz),
                    Self::at(158.0 + dx, 750.0, -0.122 + dz),
                    Self::at(144.0 + dx, (750.0 + end) * 0.5, -0.108 + dz),
                    Self::at(148.0 + dx + turn, end, -0.132 + dz),
                ],
                &[
                    (0.009, 0.007),
                    (wide * 0.75, 0.011),
                    (wide, 0.014),
                    (wide * 1.05, 0.014),
                    (wide * 0.75, 0.011),
                    (0.0005, 0.0005),
                ],
                dark,
                false,
            );
        }
        let knot = Self::at(102.0, 922.0, -0.066);
        let tie_ball = ball(
            Vec3::new(knot.x * Self::narrow(knot.y), knot.y, knot.z),
            Vec3::new(0.012, 0.023, 0.021),
            rgb(74.0, 58.0, 54.0),
        );
        self.attach(tie_ball, self.head, MaterialKind::Hair, Some(MaterialKind::Line));
        let h0 = [
            Self::at(112.0, 940.0, -0.080),
            Self::at(130.0, 966.0, -0.092),
            Self::at(150.0, 974.0, -0.112),
            Self::at(168.0, 966.0, -0.140),
        ];
        let h1 = [
            Self::at(166.0, 920.0, -0.114),
            Self::at(188.0, 890.0, -0.118),
            Self::at(192.0, 860.0, -0.120),
            Self::at(184.0, 828.0, -0.122),
        ];
        let h2 = [
            Self::at(168.0, 830.0, -0.124),
            Self::at(184.0, 800.0, -0.124),
            Self::at(196.0, 784.0, -0.124),
            Self::at(216.0, 780.0, -0.124),
        ];
        let h3 = [
            Self::at(166.0, 740.0, -0.124),
            Self::at(178.0, 712.0, -0.124),
            Self::at(190.0, 706.0, -0.124),
            Self::at(206.0, 712.0, -0.124),
        ];
        self.hairs(&[(&h0, 0.0022), (&h1, 0.0018), (&h2, 0.0020), (&h3, 0.0018)]);
        self.crown_marks();
        self.flecks();
        self.combed(&[-1.0, 1.0]);
        self.combed_sides(false);
        for x in [-88.0f32, -104.0, -122.0] {
            self.mark(
                &[(x, 930.0), (x - 10.0, 880.0), (x, 815.0), (x - 20.0, 750.0)],
                0.0012,
                None,
                HairView::Right,
            );
        }
    }
}
