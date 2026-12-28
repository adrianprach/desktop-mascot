use glam::Vec3;

use crate::core::body::{Body, MaterialKind};
use crate::core::hair::{HairView, SKULL};
use crate::core::mesh::{ball, curve, mix, rgb, smooth, strand, V3};
use crate::core::style::{ClothColour, Fringe, Hair, Tied};

type FringeLock = ([(f32, f32); 4], f32, f32);

impl Hair {
    /// Where the tips hang, in the hair's own heights: the chin is at 0.78 and the shoulders near 0.68.
    pub(crate) fn tip(self) -> f32 {
        match self {
            Hair::Pixie => 0.825,
            Hair::Crop | Hair::Tousled | Hair::Spiky | Hair::ShoulderTail | Hair::Swept => 0.846,
            Hair::Rounded => 0.795,
            Hair::NeatBob | Hair::Bob => 0.762,
            Hair::Blazer | Hair::Curls => 0.725,
            Hair::Lob | Hair::Wild => 0.700,
            Hair::Mullet | Hair::Wolf => 0.620,
            Hair::Original | Hair::Buns | Hair::Ponytail | Hair::Layered | Hair::Waves => 0.570,
            Hair::Long | Hair::Hime => 0.500,
        }
    }

    /// How uneven the tips are.
    pub(crate) fn jag(self) -> f32 {
        match self {
            Hair::NeatBob | Hair::Hime => 0.004,
            Hair::Rounded | Hair::Lob | Hair::Long => 0.012,
            Hair::Waves => 0.030,
            Hair::Wild => 0.090,
            Hair::Wolf => 0.070,
            _ => 0.045,
        }
    }

    /// How far a lock swings from side to side on its way down, and how often.
    pub(crate) fn wave(self) -> (f32, f32) {
        match self {
            Hair::Waves => (0.0085, 2.3),
            Hair::Curls => (0.0105, 4.2),
            Hair::Wild => (0.0070, 2.2),
            Hair::Layered => (0.0030, 1.4),
            Hair::Wolf => (0.0045, 1.8),
            _ => (0.0, 0.0),
        }
    }

    pub(crate) fn full(self) -> f32 {
        match self {
            Hair::Curls => 1.13,
            Hair::Wild => 1.10,
            Hair::Waves => 1.05,
            Hair::Rounded => 1.04,
            _ => 1.0,
        }
    }

    pub(crate) fn own_fringe(self) -> Fringe {
        match self {
            Hair::Pixie | Hair::Rounded | Hair::Crop | Hair::Spiky => Fringe::Side,
            Hair::NeatBob | Hair::Hime => Fringe::Blunt,
            Hair::Waves | Hair::ShoulderTail => Fringe::Curtain,
            Hair::Swept => Fringe::Back,
            _ => Fringe::Wispy,
        }
    }
}

impl Body {
    pub(crate) fn build_salon(&mut self) {
        self.fringe();
        let tie = self.style.tie();
        if tie == Tied::Original || tie.half() {
            self.loose_hair();
        } else {
            let tip = if self.style.hair.tip() > 0.76 {
                800.0
            } else {
                728.0
            };
            self.framing(tip);
            self.combed(&[-1.0, 1.0]);
            self.combed_sides(true);
        }
        if tie == Tied::Original {
            self.loose_ends();
        }
        self.crown_marks();
        self.flecks();
        if self.style.tufts {
            self.tufts();
        }
        if matches!(
            self.style.hair,
            Hair::Original | Hair::Wolf | Hair::Wild | Hair::Layered
        ) {
            self.wisps();
        }
        let tip = self.style.hair.tip();
        let long = (0.880 - tip).max(0.13);
        match tie {
            Tied::Original => {}
            Tied::High => self.tail(
                Vec3::new(0.0, 0.972, -0.098),
                [Vec3::new(0.0, 0.996, -0.132), Vec3::new(0.0, 0.940, -0.172)],
                long * 1.15,
                5,
                1.0,
                false,
            ),
            Tied::Low => self.tail(
                Vec3::new(0.0, 0.822, -0.088),
                [Vec3::new(0.0, 0.806, -0.112), Vec3::new(0.0, 0.770, -0.130)],
                long * 0.9,
                5,
                1.0,
                false,
            ),
            Tied::Side => self.tail(
                Vec3::new(0.092, 0.812, -0.030),
                [Vec3::new(0.114, 0.790, -0.010), Vec3::new(0.122, 0.745, 0.034)],
                long * 0.75,
                3,
                1.0,
                true,
            ),
            Tied::Twins => {
                for s in [-1.0f32, 1.0f32] {
                    self.tail(
                        Vec3::new(s * 0.093, 0.948, -0.050),
                        [
                            Vec3::new(s * 0.126, 0.966, -0.060),
                            Vec3::new(s * 0.160, 0.905, -0.064),
                        ],
                        long * 1.05,
                        if s < 0.0 { 4 } else { 6 },
                        0.86,
                        false,
                    );
                }
            }
            Tied::LowTwins => {
                for s in [-1.0f32, 1.0f32] {
                    self.tail(
                        Vec3::new(s * 0.098, 0.812, -0.036),
                        [
                            Vec3::new(s * 0.124, 0.792, -0.018),
                            Vec3::new(s * 0.132, 0.745, 0.030),
                        ],
                        long * 0.75,
                        if s < 0.0 { 2 } else { 3 },
                        0.80,
                        true,
                    );
                }
            }
            Tied::Braids => {
                for s in [-1.0f32, 1.0f32] {
                    self.braid(
                        &[
                            Vec3::new(s * 0.098, 0.818, -0.034),
                            Vec3::new(s * 0.122, 0.780, -0.004),
                            Vec3::new(s * 0.126, 0.725, 0.052),
                            Vec3::new(s * 0.112, 0.800 - (long * 0.78).max(0.13), 0.090),
                        ],
                        if s < 0.0 { 2 } else { 3 },
                        0.0215,
                        true,
                    );
                }
            }
            Tied::SideBraid => self.braid(
                &[
                    Vec3::new(0.094, 0.822, -0.044),
                    Vec3::new(0.124, 0.780, -0.008),
                    Vec3::new(0.122, 0.720, 0.058),
                    Vec3::new(0.100, 0.800 - (long * 0.85).max(0.14), 0.096),
                ],
                3,
                0.0265,
                true,
            ),
            Tied::Bun => {
                self.knot(Vec3::new(0.0, 1.012, -0.050), 0.048, Vec3::new(0.0, 1.0, -0.2));
                self.tuft(Vec3::new(0.0, 1.040, -0.055));
            }
            Tied::LowBun => {
                self.knot(Vec3::new(0.0, 0.832, -0.122), 0.049, Vec3::new(0.0, -0.1, -1.0));
            }
            Tied::Buns => {
                for s in [-1.0f32, 1.0f32] {
                    self.knot(
                        Vec3::new(s * 0.106, 0.950, -0.040),
                        0.042,
                        Vec3::new(s * 0.9, 0.35, 0.0),
                    );
                }
            }
            Tied::LowBuns => {
                for s in [-1.0f32, 1.0f32] {
                    self.knot(
                        Vec3::new(s * 0.112, 0.812, -0.040),
                        0.034,
                        Vec3::new(s, -0.2, 0.0),
                    );
                }
            }
            Tied::HalfTail => self.tail(
                Vec3::new(0.0, 0.965, -0.110),
                [Vec3::new(0.0, 0.984, -0.142), Vec3::new(0.0, 0.930, -0.172)],
                0.17,
                5,
                0.70,
                false,
            ),
            Tied::HalfBun => {
                self.knot(Vec3::new(0.0, 1.008, -0.052), 0.038, Vec3::new(0.0, 1.0, -0.2));
                self.tuft(Vec3::new(0.0, 1.030, -0.055));
            }
            Tied::HalfTwins => {
                for s in [-1.0f32, 1.0f32] {
                    self.tail(
                        Vec3::new(s * 0.078, 0.968, -0.036),
                        [
                            Vec3::new(s * 0.110, 0.986, -0.044),
                            Vec3::new(s * 0.140, 0.930, -0.046),
                        ],
                        0.16,
                        if s < 0.0 { 4 } else { 6 },
                        0.62,
                        false,
                    );
                }
            }
            Tied::Ribbon | Tied::Twist => self.half_ribbon(tie == Tied::Ribbon),
            Tied::Crown => {
                let c = SKULL;
                let sf = self.skull_front();
                let path: Vec<V3> = (0..=10)
                    .map(|i| {
                        let a = mix(-1.75, 1.75, i as f32 / 10.0);
                        Vec3::new(
                            a.sin() * 0.1040,
                            0.930 + 0.030 * a.cos(),
                            c.z + a.cos() * (sf - 0.024),
                        )
                    })
                    .collect();
                self.braid(&path, 0, 0.0170, false);
            }
        }
    }

    // MARK: Fringe

    /// Draws the chosen fringe. False when the cut keeps its own.
    pub(crate) fn fringe(&mut self) -> bool {
        let mut kind = self.style.fringe;
        if kind == Fringe::Original {
            if self.style.hair.designed() {
                self.own_fringe();
                return false;
            }
            kind = self.style.hair.own_fringe();
        }
        let both = |list: &[FringeLock]| -> Vec<FringeLock> {
            let mut out = Vec::with_capacity(list.len() * 2);
            out.extend_from_slice(list);
            for &(pts, w, lift) in list {
                out.push((
                    [
                        (-pts[0].0, pts[0].1),
                        (-pts[1].0, pts[1].1),
                        (-pts[2].0, pts[2].1),
                        (-pts[3].0, pts[3].1),
                    ],
                    w,
                    lift + 0.001,
                ));
            }
            out
        };
        match kind {
            Fringe::Original => {}
            Fringe::Blunt | Fringe::Short => {
                let end = if kind == Fringe::Blunt { 866.0f32 } else { 902.0 };
                let locks: Vec<FringeLock> = (0..11usize)
                    .map(|i| {
                        let x = -90.0 + i as f32 * 18.0;
                        (
                            [
                                (x * 0.34, 976.0),
                                (x * 0.78, 944.0),
                                (x * 0.95, end + 34.0),
                                (x, end - x.abs() * 0.05 + ((i * 3) % 4) as f32 * 1.2),
                            ],
                            0.0142,
                            if i % 2 == 0 { 0.001 } else { 0.004 },
                        )
                    })
                    .collect();
                self.cut_fringe(&locks, true);
                if kind == Fringe::Short {
                    let sides = both(&[(
                        [(30.0, 974.0), (74.0, 940.0), (92.0, 896.0), (97.0, 842.0)],
                        0.015,
                        0.000,
                    )]);
                    self.cut_fringe(&sides, false);
                }
            }
            Fringe::Wispy => {
                let mut locks = both(&[
                    ([(30.0, 972.0), (74.0, 936.0), (92.0, 895.0), (96.0, 838.0)], 0.017, 0.000),
                    ([(26.0, 974.0), (60.0, 942.0), (72.0, 902.0), (70.0, 852.0)], 0.012, 0.003),
                ]);
                for i in 0..7usize {
                    let x = -51.0 + i as f32 * 17.0;
                    let m = ((i * 5) % 7) as f32;
                    locks.push((
                        [
                            (x * 0.4, 976.0),
                            (x * 0.8, 946.0),
                            (x, 908.0),
                            (x + m - 3.0, 862.0 + m * 4.0),
                        ],
                        0.0092,
                        (i % 3) as f32 * 0.0025 + 0.003,
                    ));
                }
                self.cut_fringe(&locks, false);
            }
            Fringe::Curtain => {
                let locks = both(&[
                    ([(5.0, 981.0), (42.0, 958.0), (78.0, 912.0), (97.0, 826.0)], 0.018, 0.000),
                    ([(4.0, 982.0), (30.0, 958.0), (64.0, 914.0), (88.0, 836.0)], 0.017, 0.004),
                    ([(3.0, 982.0), (18.0, 960.0), (42.0, 922.0), (70.0, 868.0)], 0.013, 0.007),
                ]);
                self.cut_fringe(&locks, false);
            }
            Fringe::Side => {
                self.cut_fringe(
                    &[
                        ([(-34.0, 976.0), (14.0, 958.0), (68.0, 922.0), (96.0, 838.0)], 0.021, 0.000),
                        ([(-35.0, 976.0), (0.0, 954.0), (48.0, 915.0), (86.0, 858.0)], 0.020, 0.003),
                        ([(-36.0, 976.0), (-16.0, 950.0), (20.0, 914.0), (62.0, 868.0)], 0.018, 0.006),
                        ([(-36.0, 975.0), (-30.0, 946.0), (-10.0, 912.0), (26.0, 872.0)], 0.015, 0.008),
                        ([(-38.0, 975.0), (-66.0, 940.0), (-88.0, 898.0), (-96.0, 838.0)], 0.018, 0.000),
                        ([(-37.0, 975.0), (-54.0, 944.0), (-68.0, 906.0), (-72.0, 862.0)], 0.014, 0.003),
                        ([(-37.0, 975.0), (-43.0, 944.0), (-44.0, 910.0), (-34.0, 876.0)], 0.012, 0.005),
                    ],
                    false,
                );
            }
            Fringe::Back if self.style.hair == Hair::Swept => self.swept_up(),
            Fringe::Back => {
                let c = SKULL;
                let sf = self.skull_front();
                for i in 0..11usize {
                    let a = (i as f32 / 10.0 - 0.5) * 2.5;
                    let x = a.sin();
                    let z = a.cos();
                    self.lock(
                        &[
                            Vec3::new(x * 0.088, 0.926 - 0.040 * x.abs(), c.z + z * 0.092),
                            Vec3::new(x * 0.101, 0.948, c.z + z * (sf - 0.018)),
                            Vec3::new(x * 0.086, 0.976, c.z + z * sf * 0.68),
                            Vec3::new(x * 0.040, 1.000, c.z - 0.010),
                        ],
                        &[
                            (0.012, 0.004),
                            (0.017, 0.006),
                            (0.017, 0.005),
                            (0.0005, 0.0005),
                        ],
                        if i % 2 == 0 { 0.0 } else { 0.16 },
                        false,
                    );
                }
            }
        }
        true
    }

    // MARK: Loose hair

    fn loose_hair(&mut self) {
        let h = self.style.hair;
        let end = h.tip();
        let full = h.full();
        if h.designed() {
            self.designed_lengths();
            return;
        }
        self.texture = h.wave();
        if end > 0.72 || h == Hair::Lob || h == Hair::Wild {
            let turn_in = if h == Hair::NeatBob || h == Hair::Rounded {
                0.106
            } else if h == Hair::Lob {
                0.120
            } else {
                0.118
            };
            if h.cropped() {
                self.curtain(17, 0.824, (0.101, 0.074), 0.030, 0.019, 0.0, 1.10, 3, 0.92);
                let c = SKULL;
                for row in 0..2usize {
                    for i in 0..13usize {
                        if row == 0 && (i as f32 / 13.0 * std::f32::consts::TAU).cos() > 0.45 {
                            continue;
                        }
                        let a = (i as f32 + row as f32 * 0.5) / 13.0 * std::f32::consts::TAU;
                        let u = ((i * 7 + row * 3) % 5) as f32 / 5.0;
                        let x = a.sin();
                        let z = a.cos();
                        let low = if row == 0 {
                            0.892 + 0.022 * u
                        } else {
                            0.948 + 0.014 * u
                        };
                        let r = if row == 0 { 0.112 } else { 0.098 };
                        self.lock(
                            &[
                                Vec3::new(x * 0.018, 0.996 + 0.008 * u, c.z - 0.016 + z * 0.018),
                                Vec3::new(x * 0.066, 0.990 + 0.010 * u, c.z + z * 0.062),
                                Vec3::new(
                                    x * r * 0.97,
                                    mix(low, 0.985, 0.50),
                                    c.z + z * r * 0.94,
                                ),
                                Vec3::new(x * (r + 0.004), low, c.z + z * r),
                            ],
                            &[
                                (0.006, 0.004),
                                (0.018, 0.007),
                                (0.017, 0.008),
                                (0.0005, 0.0005),
                            ],
                            if i % 3 == 0 { 0.12 } else { 0.0 },
                            false,
                        );
                    }
                }
            } else {
                self.curtain(
                    8,
                    end + 0.016,
                    (0.110 * full, 0.100 * full),
                    h.jag(),
                    0.034,
                    0.9,
                    1.0,
                    0,
                    0.96,
                );
                if end > 0.78 {
                    self.curtain(
                        10,
                        end + 0.004,
                        (0.119 * full, 0.104 * full),
                        h.jag(),
                        0.030,
                        0.0,
                        1.22,
                        3,
                        0.98,
                    );
                } else {
                    self.curtain(
                        12,
                        end,
                        (0.123 * full, turn_in * full),
                        h.jag(),
                        0.030,
                        0.0,
                        1.22,
                        1,
                        0.98,
                    );
                }
            }
            if h == Hair::Curls || h == Hair::Wild {
                self.curtain(
                    9,
                    end + 0.050,
                    (0.127 * full, 0.130 * full),
                    h.jag() + 0.020,
                    0.028,
                    0.0,
                    1.18,
                    2,
                    0.96,
                );
            }
        } else {
            self.mane(end);
            if matches!(h, Hair::Layered | Hair::Waves | Hair::Mullet | Hair::Wolf) {
                self.curtain(
                    9,
                    0.740,
                    (0.126 * full, 0.134 * full),
                    0.060,
                    0.027,
                    0.0,
                    1.15,
                    2,
                    1.0,
                );
            }
        }
        let front = if h == Hair::Mullet {
            0.800
        } else if h == Hair::Wolf {
            0.730
        } else {
            end.max(if h == Hair::Curls { 0.735 } else { 0.560 })
        };
        for s in [-1.0f32, 1.0f32] {
            let j = h.jag() * if s < 0.0 { 0.2 } else { -0.2 };
            if h.cropped() {
                self.lock(
                    &[
                        Vec3::new(s * 0.064, 0.956, 0.026),
                        Vec3::new(s * 0.099, 0.918, 0.034),
                        Vec3::new(s * 0.095, 0.880, 0.030),
                        Vec3::new(s * 0.088, 0.846, 0.028),
                    ],
                    &[(0.008, 0.005), (0.014, 0.008), (0.009, 0.006), (0.0005, 0.0005)],
                    0.0,
                    false,
                );
                self.lock(
                    &[
                        Vec3::new(s * 0.068, 0.956, -0.004),
                        Vec3::new(s * 0.108, 0.920, -0.012),
                        Vec3::new(s * 0.106, 0.888, -0.016),
                        Vec3::new(s * 0.102, 0.868, -0.014),
                    ],
                    &[(0.008, 0.005), (0.017, 0.009), (0.013, 0.008), (0.0005, 0.0005)],
                    0.08,
                    false,
                );
                continue;
            }
            if h == Hair::Pixie {
                self.lock(
                    &[
                        Vec3::new(s * 0.064, 0.956, 0.026),
                        Vec3::new(s * 0.101, 0.912, 0.030),
                        Vec3::new(s * 0.102, 0.872, 0.022),
                        Vec3::new(s * 0.095, 0.832 + j, 0.026),
                    ],
                    &[(0.008, 0.005), (0.016, 0.009), (0.013, 0.008), (0.0005, 0.0005)],
                    0.0,
                    false,
                );
                self.lock(
                    &[
                        Vec3::new(s * 0.070, 0.950, -0.010),
                        Vec3::new(s * 0.112, 0.905, -0.022),
                        Vec3::new(s * 0.117, 0.862, -0.030),
                        Vec3::new(s * 0.114, 0.818 - j, -0.036),
                    ],
                    &[(0.008, 0.005), (0.018, 0.010), (0.016, 0.010), (0.0005, 0.0005)],
                    0.08,
                    false,
                );
                continue;
            }
            if h == Hair::Hime {
                self.lock(
                    &[
                        Vec3::new(s * 0.064, 0.956, 0.036),
                        Vec3::new(s * 0.098, 0.912, 0.046),
                        Vec3::new(s * 0.101, 0.850, 0.040),
                        Vec3::new(s * 0.099, 0.800, 0.044),
                        Vec3::new(s * 0.098, 0.782, 0.046),
                    ],
                    &[
                        (0.008, 0.005),
                        (0.018, 0.009),
                        (0.019, 0.009),
                        (0.019, 0.008),
                        (0.018, 0.005),
                    ],
                    0.0,
                    true,
                );
            }
            if front > 0.68 {
                let tuck = if h == Hair::NeatBob || h == Hair::Rounded {
                    0.088
                } else {
                    0.098
                };
                self.lock(
                    &[
                        Vec3::new(s * 0.064, 0.956, 0.020),
                        Vec3::new(s * 0.101 * full, 0.910, 0.024),
                        Vec3::new(s * 0.108 * full, 0.850, 0.016),
                        Vec3::new(s * 0.108 * full, mix(0.850, front, 0.6), 0.018),
                        Vec3::new(s * tuck * full, front + j, 0.032),
                    ],
                    &[
                        (0.008, 0.005),
                        (0.019, 0.010),
                        (0.021, 0.012),
                        (0.018, 0.011),
                        (0.0005, 0.0005),
                    ],
                    0.12,
                    false,
                );
                self.lock(
                    &[
                        Vec3::new(s * 0.062, 0.958, 0.030),
                        Vec3::new(s * 0.098 * full, 0.912, 0.042),
                        Vec3::new(s * 0.100 * full, 0.850, 0.034),
                        Vec3::new(s * 0.099 * full, mix(0.850, front, 0.6), 0.038),
                        Vec3::new(s * (tuck - 0.008) * full, front + 0.012 - j, 0.050),
                    ],
                    &[
                        (0.008, 0.005),
                        (0.016, 0.009),
                        (0.016, 0.010),
                        (0.013, 0.009),
                        (0.0005, 0.0005),
                    ],
                    0.0,
                    false,
                );
            } else {
                self.lock(
                    &[
                        Vec3::new(s * 0.064, 0.956, 0.022),
                        Vec3::new(s * 0.100, 0.910, 0.030),
                        Vec3::new(s * 0.101, 0.845, 0.022),
                        Vec3::new(s * 0.106, 0.770, 0.040),
                        Vec3::new(s * 0.106, 0.715, 0.074),
                        Vec3::new(s * 0.102, mix(0.715, front, 0.6), 0.098),
                        Vec3::new(s * 0.094, front + j, 0.104),
                    ],
                    &[
                        (0.008, 0.005),
                        (0.018, 0.009),
                        (0.017, 0.010),
                        (0.018, 0.011),
                        (0.017, 0.010),
                        (0.014, 0.009),
                        (0.0005, 0.0005),
                    ],
                    0.25,
                    false,
                );
                self.lock(
                    &[
                        Vec3::new(s * 0.062, 0.958, 0.030),
                        Vec3::new(s * 0.098, 0.912, 0.040),
                        Vec3::new(s * 0.097, 0.845, 0.032),
                        Vec3::new(s * 0.096, 0.770, 0.052),
                        Vec3::new(s * 0.092, 0.715, 0.086),
                        Vec3::new(s * 0.084, mix(0.715, front, 0.6) + 0.02, 0.106),
                        Vec3::new(s * 0.074, front + 0.040 - j, 0.110),
                    ],
                    &[
                        (0.008, 0.005),
                        (0.015, 0.009),
                        (0.013, 0.009),
                        (0.014, 0.010),
                        (0.013, 0.009),
                        (0.010, 0.008),
                        (0.0005, 0.0005),
                    ],
                    0.0,
                    false,
                );
            }
            let side = end.max(if h == Hair::Mullet || h == Hair::Wolf {
                0.700
            } else {
                0.600
            });
            let over = side < 0.68;
            self.lock(
                &[
                    Vec3::new(s * 0.074, 0.946, -0.030),
                    Vec3::new(s * 0.114 * full, 0.895, -0.036),
                    Vec3::new(s * 0.121 * full, 0.835, -0.036),
                    Vec3::new(
                        s * if over { 0.136 } else { 0.121 } * full,
                        mix(0.835, side, 0.6),
                        -0.040,
                    ),
                    Vec3::new(
                        s * if over { 0.150 } else { 0.108 } * full,
                        side + j,
                        if over { -0.056 } else { -0.030 },
                    ),
                ],
                &[
                    (0.010, 0.006),
                    (0.021, 0.011),
                    (0.024, 0.013),
                    (0.020, 0.012),
                    (0.0005, 0.0005),
                ],
                0.08,
                false,
            );
        }
        if h == Hair::Wolf {
            for s in [-1.0f32, 1.0f32] {
                let zs = [-0.034f32, 0.004, -0.028];
                let outs = [0.146f32, 0.132, 0.150];
                for (k, y) in [0.826f32, 0.784, 0.738].into_iter().enumerate() {
                    let z = zs[k];
                    let out = outs[k] + if s > 0.0 { 0.004 } else { 0.0 };
                    self.lock(
                        &[
                            Vec3::new(s * 0.066, 0.950, z),
                            Vec3::new(s * 0.108, 0.905, z - 0.002),
                            Vec3::new(s * 0.122, mix(0.905, y, 0.55), z - 0.006),
                            Vec3::new(s * 0.122, y + 0.022, z - 0.010),
                            Vec3::new(s * out, y, z - 0.018),
                        ],
                        &[
                            (0.008, 0.005),
                            (0.018, 0.009),
                            (0.020, 0.011),
                            (0.013, 0.008),
                            (0.0005, 0.0005),
                        ],
                        if k == 1 { 0.10 } else { 0.0 },
                        false,
                    );
                }
            }
        }
        if h == Hair::Wild {
            for i in 0..15usize {
                let a = i as f32 * 2.4 + 0.7;
                let y = 0.962 - (i % 5) as f32 * 0.030;
                let r = (1.0 - ((y - 0.875) / 0.135).powi(2)).max(0.05).sqrt();
                let out = 0.052 + (i % 4) as f32 * 0.007;
                let z = -0.4 * a.cos().abs() - 0.15;
                let d = Vec3::new(a.sin(), 0.0, z).normalize();
                let p = Vec3::new(d.x * 0.108 * r, y, -0.008 + d.z * 0.115 * r);
                self.lock(
                    &[
                        p * Vec3::new(0.6, 1.0, 0.6) + Vec3::new(0.0, 0.004, 0.0),
                        p + Vec3::new(0.0, 0.004, 0.0),
                        p + d * out * 0.5 - Vec3::new(0.0, 0.010, 0.0),
                        p + d * out - Vec3::new(0.0, 0.030 - (i % 3) as f32 * 0.014, 0.0),
                    ],
                    &[(0.008, 0.005), (0.015, 0.007), (0.010, 0.005), (0.0005, 0.0005)],
                    0.0,
                    false,
                );
            }
        }
        self.loose_sides(if end > 0.75 { 850.0 } else { 806.0 });
        for x in [-70.0f32, -35.0, 0.0, 35.0, 70.0] {
            self.mark(
                &[(x * 0.6, 960.0), (x, 900.0), (x * 1.05, 838.0)],
                0.0011,
                None,
                HairView::Back,
            );
        }
        self.texture = (0.0, 0.0);
    }

    /// Long hair down her back, lying outside her clothes from the shoulders on.
    pub(crate) fn mane(&mut self, end: f32) {
        let jag = self.style.hair.jag();
        let hime = self.style.hair == Hair::Hime;
        for layer in 0..2usize {
            let count = if layer == 0 { 8usize } else { 13usize };
            let k = if layer == 0 { 0.93 } else { 1.0 };
            for i in 0..count {
                let a = 1.14 * (2.0 * i as f32 / (count - 1) as f32 - 1.0);
                let x = a.sin();
                let z = -a.cos();
                let j = (((i * 5 + layer * 3) % 7) as f32 / 7.0 - 0.5) * jag;
                let tip = end + j + 0.030 * x.abs() + if layer == 0 { 0.02 } else { 0.0 };
                let deep = if layer == 0 { 0.012 } else { 0.0 };
                self.lock(
                    &[
                        Vec3::new(x * 0.050, 0.964, z * 0.055 - 0.008),
                        Vec3::new(x * 0.103 * k, 0.916, z * 0.108 * k - 0.008),
                        Vec3::new(x * 0.121 * k, 0.840, z * 0.118 * k - 0.006),
                        Vec3::new(x * 0.124 * k, 0.750, z * 0.120 * k - 0.006),
                        Vec3::new(x * 0.138, 0.670, -0.104 + z * 0.042 + deep),
                        Vec3::new(x * 0.142, mix(0.670, tip, 0.6), -0.106 + z * 0.046 + deep),
                        Vec3::new(x * 0.136, tip, -0.104 + z * 0.044 + deep),
                    ],
                    &[
                        (0.008, 0.005),
                        (0.026, 0.009),
                        (0.030, 0.012),
                        (0.028, 0.012),
                        (0.026, 0.011),
                        (0.020, 0.010),
                        if hime { (0.015, 0.004) } else { (0.0005, 0.0005) },
                    ],
                    if layer == 0 {
                        0.9
                    } else {
                        (j / jag.max(0.001)).max(0.0) * 0.3
                    },
                    hime,
                );
            }
        }
    }

    // MARK: Ties

    fn band(&self) -> V3 {
        if self.style.extra_colour == ClothColour::Wine {
            rgb(74.0, 58.0, 54.0)
        } else {
            self.tint.extra
        }
    }

    /// A tail from a tie, through two points as it leaves her head, then hanging `long` below them.
    #[allow(clippy::too_many_arguments)]
    fn tail(
        &mut self,
        knot: V3,
        bend: [V3; 2],
        long: f32,
        group: usize,
        slim: f32,
        forward: bool,
    ) {
        self.swings = Some(group);
        self.texture = self.style.hair.wave();
        let b = bend[1];
        let side: f32 = if b.x == 0.0 {
            0.0
        } else if b.x < 0.0 {
            -1.0
        } else {
            1.0
        };
        let end = b.y - long;
        let offsets = [
            (0.0f32, -0.6f32),
            (-0.85, 0.1),
            (0.85, 0.0),
            (-0.40, 0.75),
            (0.45, 0.70),
            (0.0, 0.25),
        ];
        for (i, o) in offsets.into_iter().enumerate() {
            let off = Vec3::new(o.0, 0.0, o.1) * 0.019 * slim;
            let last = end + ((i * 5) % 7) as f32 / 7.0 * 0.055;
            let middle = mix(b.y, last, 0.5);
            let lie = if forward {
                b.z.max(0.094)
            } else if side == 0.0 {
                b.z.min(-0.146)
            } else {
                b.z
            };
            let x = b.x + side * if forward { -0.012 } else { 0.012 };
            self.lock(
                &[
                    knot,
                    bend[0] + off * 0.8,
                    b + off * 1.15,
                    Vec3::new(x, middle, mix(b.z, lie, 0.8)) + off * 1.25,
                    Vec3::new(x - side * 0.006, last, lie) + off * 0.6,
                ],
                &[
                    (0.010 * slim, 0.009 * slim),
                    (0.019 * slim, 0.013 * slim),
                    (0.024 * slim, 0.015 * slim),
                    (0.021 * slim, 0.013 * slim),
                    (0.0005, 0.0005),
                ],
                if i == 0 {
                    0.55
                } else {
                    (i % 3) as f32 * 0.10
                },
                false,
            );
        }
        let p = Self::place(knot);
        let d = (bend[0] - knot).normalize();
        let band = self.band();
        let tie_ball = ball(p + d * 0.004, Vec3::splat(0.019) * (0.72 + 0.28 * slim), band);
        self.attach(tie_ball, self.head, MaterialKind::Hair, Some(MaterialKind::Line));
        self.swings = None;
        self.texture = (0.0, 0.0);
    }

    /// Where a lock would put a point, since hair is drawn narrower below the crown.
    fn place(p: V3) -> V3 {
        Vec3::new(p.x * Self::narrow(p.y), p.y, p.z)
    }

    /// Plump crossings, one from each side in turn, thinning toward the tie.
    fn braid(&mut self, path: &[V3], group: usize, wide: f32, end: bool) {
        let path: Vec<V3> = path.iter().copied().map(Self::place).collect();
        let total: f32 = path.windows(2).map(|w| (w[1] - w[0]).length()).sum();
        let n = ((total / (wide * 0.62)) as usize).max(6);
        let hair = self.tint.hair;
        let light = self.tint.light;
        let grp = group as f32;
        for k in 0..n {
            let t = (k as f32 + 0.5) / n as f32;
            let p = curve(&path, t);
            let d = (curve(&path, (t + 0.03).min(1.0)) - curve(&path, (t - 0.03).max(0.0)))
                .normalize();
            let mid = SKULL;
            let out = (Vec3::new(
                p.x - mid.x,
                if end { 0.0 } else { 0.35 * (p.y - mid.y) },
                p.z - mid.z,
            ) + Vec3::new(0.0, 0.0, if end { 0.02 } else { 0.0 }))
            .normalize();
            let side = d.cross(out).normalize();
            let s = if k % 2 == 0 { 1.0f32 } else { -1.0 };
            let w = wide * if end { 1.0 - 0.30 * t } else { 1.0 };
            let m = strand(
                &[
                    p + side * s * w * 0.95 - d * w * 0.80,
                    p + side * s * w * 0.50 + out * w * 0.25,
                    p - side * s * w * 0.35 + d * w * 0.75,
                ],
                &[
                    (w * 0.36, w * 0.34),
                    (w * 0.78, w * 0.66),
                    (w * 0.28, w * 0.28),
                ],
                hair * if k % 2 == 0 { 1.0 } else { 0.95 },
                None,
                12,
                14,
                false,
                |_| out,
            )
            .swinging(|_| grp);
            self.attach(m, self.head, MaterialKind::Hair, Some(MaterialKind::HairLine));
        }
        if !end {
            return;
        }
        let p = *path.last().unwrap();
        let d = (p - path[path.len() - 2]).normalize();
        let band = self.band();
        let tie_ball =
            ball(p, Vec3::new(wide * 0.62, wide * 0.50, wide * 0.62), band).swinging(|_| grp);
        self.attach(
            tie_ball,
            self.head,
            MaterialKind::Hair,
            Some(MaterialKind::HairLine),
        );
        for s in [-1.0f32, 0.0, 1.0] {
            let m = strand(
                &[
                    p,
                    p + d * 0.016 + Vec3::new(s * 0.006, 0.0, 0.0),
                    p + d * 0.036 + Vec3::new(s * 0.007, 0.0, 0.0),
                ],
                &[
                    (wide * 0.30, wide * 0.28),
                    (wide * 0.42, wide * 0.36),
                    (0.0005, 0.0005),
                ],
                hair,
                Some(light),
                14,
                14,
                false,
                |_| Vec3::Z,
            )
            .swinging(|_| grp);
            self.attach(m, self.head, MaterialKind::Hair, Some(MaterialKind::HairLine));
        }
    }

    /// Hair wound into a bun that sits out along `away`.
    fn knot(&mut self, c: V3, r: f32, away: V3) {
        let c = Self::place(c);
        let axis = away.normalize();
        let up = if axis.y.abs() > 0.8 { Vec3::Z } else { Vec3::Y };
        let u = axis.cross(up).normalize();
        let v = axis.cross(u);
        let hair = self.tint.hair;
        let line_col = self.tint.hair_dark * 0.72;
        let band = self.band();
        let bun = ball(c, Vec3::new(r, r * 0.96, r), hair);
        self.attach(bun, self.head, MaterialKind::Hair, Some(MaterialKind::Line));
        for k in 0..7usize {
            let turn = k as f32 / 7.0 * std::f32::consts::TAU;
            let path: Vec<V3> = (0..=8)
                .map(|i| {
                    let t = i as f32 / 8.0;
                    let tilt = mix(0.25, 1.5, t);
                    let a = turn + t * 1.9;
                    c + (axis * tilt.cos() + (u * a.cos() + v * a.sin()) * tilt.sin())
                        * r
                        * Vec3::new(1.015, 0.98, 1.015)
                })
                .collect();
            let m = strand(
                &path,
                &[
                    (0.0003, 0.0003),
                    (0.0013, 0.0006),
                    (0.0011, 0.0006),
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
        let foot = c - axis * r * 0.80;
        let ring: Vec<V3> = (0..=16)
            .map(|i| {
                let a = i as f32 / 16.0 * std::f32::consts::TAU;
                foot + (u * a.cos() + v * a.sin()) * r * 0.62
            })
            .collect();
        let tie = strand(
            &ring,
            &[(0.0048, 0.0040), (0.0048, 0.0040)],
            band,
            None,
            40,
            10,
            false,
            |p| p - foot,
        );
        self.attach(tie, self.head, MaterialKind::Hair, Some(MaterialKind::Line));
    }

    /// Ends sticking out of a bun.
    fn tuft(&mut self, p: V3) {
        for s in [-1.0f32, 1.0f32] {
            self.lock(
                &[
                    p,
                    p + Vec3::new(s * 0.022, 0.016, -0.004),
                    p + Vec3::new(s * 0.044, 0.018, -0.010),
                    p + Vec3::new(s * 0.060, 0.006, -0.016),
                ],
                &[(0.005, 0.004), (0.007, 0.005), (0.005, 0.004), (0.0005, 0.0005)],
                0.0,
                false,
            );
        }
    }

    /// Fine strands that have worked loose.
    fn wisps(&mut self) {
        let gathered = self.style.gathered();
        for s in [-1.0f32, 1.0f32] {
            let w = if s < 0.0 { 0.0 } else { 0.012 };
            let h0 = [
                Vec3::new(s * 0.100, 0.905, 0.020),
                Vec3::new(s * 0.126, 0.880, 0.022),
                Vec3::new(s * 0.138, 0.846 + w, 0.020),
                Vec3::new(s * 0.134, 0.806 + w, 0.016),
            ];
            let h1 = [
                Vec3::new(s * 0.104, 0.860, -0.030),
                Vec3::new(s * 0.126, 0.830, -0.034),
                Vec3::new(s * 0.140, 0.806 - w, -0.040),
                Vec3::new(s * 0.158, 0.796 - w, -0.050),
            ];
            self.hairs(&[(&h0, 0.0020), (&h1, 0.0022)]);
            if gathered {
                self.lock(
                    &[
                        Vec3::new(s * 0.050, 0.850, -0.070),
                        Vec3::new(s * 0.058, 0.815, -0.076),
                        Vec3::new(s * 0.064, 0.785, -0.074),
                        Vec3::new(s * 0.078, 0.752 + w, -0.080),
                    ],
                    &[(0.005, 0.004), (0.008, 0.005), (0.006, 0.004), (0.0005, 0.0005)],
                    0.15,
                    false,
                );
            }
        }
    }

    /// Two strands drawn round to the back and tied with a bow.
    fn half_ribbon(&mut self, bow: bool) {
        let band = self.band();
        let color = self.tint.extra;
        for s in [-1.0f32, 1.0f32] {
            for (y, lift) in [(0.918f32, 0.006f32), (0.904, 0.003)] {
                let path: Vec<V3> = (0..=6)
                    .map(|i| {
                        let a = mix(1.05, 3.10, i as f32 / 6.0);
                        let r = (1.0 - ((y - 0.875) / 0.135).powi(2)).sqrt();
                        Vec3::new(
                            s * a.sin() * (0.116 + lift) * r / (1.0 - 0.17 * smooth(0.96, 0.87, y)),
                            y - 0.012 * (a * 1.4 - 1.4).sin(),
                            -0.008 + a.cos() * (0.124 + lift) * r,
                        )
                    })
                    .collect();
                self.lock(
                    &path,
                    &[
                        (0.005, 0.004),
                        (0.011, 0.007),
                        (0.011, 0.007),
                        (0.009, 0.006),
                        (0.005, 0.004),
                    ],
                    0.0,
                    false,
                );
            }
            if !bow {
                if s > 0.0 {
                    let b = ball(
                        Vec3::new(0.0, 0.908, -0.136),
                        Vec3::new(0.016, 0.013, 0.009),
                        band,
                    );
                    self.attach(b, self.head, MaterialKind::Hair, Some(MaterialKind::Line));
                }
                continue;
            }
            let c = Vec3::new(0.0, 0.908, -0.142);
            let wing = strand(
                &[
                    c,
                    c + Vec3::new(s * 0.026, 0.012, -0.006),
                    c + Vec3::new(s * 0.058, 0.012, 0.004),
                ],
                &[(0.007, 0.007), (0.022, 0.011), (0.027, 0.005)],
                color,
                None,
                18,
                18,
                false,
                |_| -Vec3::Z,
            );
            self.attach(wing, self.head, MaterialKind::Hair, Some(MaterialKind::Line));
            let tail = strand(
                &[
                    c,
                    c + Vec3::new(s * 0.014, -0.034, -0.006),
                    c + Vec3::new(s * 0.026, -0.076, -0.004),
                ],
                &[(0.006, 0.004), (0.010, 0.0035), (0.013, 0.003)],
                color * 0.88,
                None,
                16,
                14,
                false,
                |_| -Vec3::Z,
            )
            .swinging(|_| 5.0);
            self.attach(tail, self.head, MaterialKind::Hair, Some(MaterialKind::HairLine));
            if s > 0.0 {
                let knot = ball(
                    c + Vec3::new(0.0, 0.0, -0.005),
                    Vec3::new(0.011, 0.012, 0.010),
                    color * 0.9,
                );
                self.attach(knot, self.head, MaterialKind::Hair, Some(MaterialKind::Line));
            }
        }
    }
}
