//! The newer tops, trousers, shoes and accessories (port of `mac/Sources/Wardrobe.swift`).
//! The enums and their shapes are in `style.rs`.

use std::f32::consts::{FRAC_PI_2, TAU};

use glam::{Quat, Vec3};

use crate::core::body::{Body, BuiltMesh, DrawPart, MaterialKind, ink_color, red_color};
use crate::core::hair::SKULL;
use crate::core::mesh::{Mesh, Ring, V3, ball, mix, rgb, skin_rings, smooth, stack, strand};
use crate::core::outfit::{flip, pts, strides};
use crate::core::style::{Bottom, Headwear, Shoes, Top};

impl Body {
    // MARK: Tops

    pub(crate) fn dress_new(&mut self) {
        let cloth = self.tint.cloth;
        let dark = cloth * 0.62;
        match self.style.top {
            Top::Tee | Top::Jersey => {
                self.shell(cloth);
                self.neck_band(cloth * 0.84);
                self.ink(
                    &pts![(-70, 640), (-60, 600), (-62, 560)],
                    0.0010,
                    dark,
                    0.0022,
                    true,
                );
                self.ink(
                    &pts![(74, 630), (62, 590), (66, 540)],
                    0.0010,
                    dark,
                    0.0022,
                    true,
                );
                self.ink(
                    &pts![(30, 470), (44, 440), (46, 410)],
                    0.0009,
                    dark,
                    0.0022,
                    true,
                );
                for front in [true, false] {
                    self.ink(
                        &pts![(-140, 403), (0, 399), (140, 403)],
                        0.0006,
                        dark,
                        0.0022,
                        front,
                    );
                }
            }
            Top::Shirt => {
                self.shell(cloth);
                self.shirt_collar((cloth * 1.03).min(Vec3::splat(0.95)));
                self.ink(
                    &pts![(6, 676), (6, 540), (7, 412)],
                    0.0007,
                    dark,
                    0.0022,
                    true,
                );
                for y in [600.0f32, 548.0, 496.0, 444.0] {
                    self.button(0.0, y, 0.0040, cloth * 0.72);
                }
                self.patch_full(
                    &pts![(48, 624), (49, 586)],
                    &pts![(76, 624), (76, 588)],
                    0.0024,
                    cloth * 0.98,
                    true,
                    0.8,
                    16,
                );
                self.bow_tie(red_color() * 1.08);
            }
            Top::Sweater => {
                self.shell(cloth);
                self.ribs(424.0, 390.0, dark);
                let neck = self.shaded(
                    stack(
                        &[
                            (0.712, 0.050, 0.050, 0.054),
                            (0.726, 0.043, 0.045, 0.049),
                            (0.742, 0.036, 0.039, 0.043),
                            (0.752, 0.0385, 0.041, 0.045),
                            (0.757, 0.034, 0.037, 0.041),
                            (0.752, 0.028, 0.030, 0.033),
                        ],
                        0.0,
                        0.0,
                        cloth * 0.96,
                        5,
                        72,
                    ),
                    |p| 0.90 + 0.14 * (p.x.atan2(p.z) * 18.0).sin().abs(),
                );
                self.sew_plain(neck);
            }
            Top::Hoodie => {
                self.shell(cloth);
                self.hood(cloth * 0.95);
                self.ribs(410.0, 376.0, dark);
                self.patch_full(
                    &pts![(-46, 500), (-76, 440), (-74, 418)],
                    &pts![(46, 500), (76, 440), (74, 418)],
                    0.0028,
                    cloth * 0.95,
                    true,
                    1.0,
                    16,
                );
                for s in [-1.0f32, 1.0] {
                    self.loose_fn = Some(self.hang(664.0, 590.0));
                    let cord = strand(
                        &[
                            self.on(s * 13.0, 676.0, 0.013, true),
                            self.on(s * 15.0, 640.0, 0.010, true),
                            self.on(s * 17.0, 602.0, 0.008, true),
                        ],
                        &[(0.0024, 0.0020), (0.0024, 0.0020), (0.0030, 0.0024)],
                        (cloth * 1.5).min(Vec3::splat(0.88)),
                        None,
                        16,
                        10,
                        false,
                        |_| Vec3::Z,
                    );
                    self.sew_fabric(cord);
                    self.loose_fn = None;
                    self.ink(
                        &flip(s, &pts![(84, 600), (92, 560), (88, 500)]),
                        0.0010,
                        dark,
                        0.0022,
                        true,
                    );
                }
            }
            Top::Bomber => {
                self.shell(cloth);
                self.ribs(436.0, 404.0, dark);
                self.open_front(rgb(58.0, 58.0, 64.0), cloth * 0.86, 404.0);
                self.ring_collar(cloth * 0.72, false);
                for s in [-1.0f32, 1.0] {
                    self.patch_full(
                        &flip(s, &pts![(72, 520), (90, 470)]),
                        &flip(s, &pts![(82, 524), (100, 474)]),
                        0.0026,
                        cloth * 0.80,
                        true,
                        0.7,
                        4,
                    );
                    self.ink(
                        &flip(s, &pts![(88, 610), (96, 566), (92, 520)]),
                        0.0012,
                        dark,
                        0.0022,
                        true,
                    );
                }
                self.ink(
                    &pts![(-60, 640), (0, 632), (60, 640)],
                    0.0008,
                    dark,
                    0.0022,
                    false,
                );
                self.ink(
                    &pts![(-40, 560), (0, 530), (48, 540)],
                    0.0014,
                    dark,
                    0.0022,
                    false,
                );
            }
            Top::Track => {
                let white = rgb(218.0, 214.0, 206.0);
                self.shell(cloth);
                self.ribs(428.0, 396.0, dark);
                self.ring_collar(cloth * 0.90, true);
                self.patch_full(
                    &pts![(-3, 742), (-3, 400)],
                    &pts![(3, 742), (3, 400)],
                    0.0024,
                    white * 0.86,
                    true,
                    0.7,
                    4,
                );
                for s in [-1.0f32, 1.0] {
                    self.ink(
                        &flip(s, &pts![(84, 520), (96, 470)]),
                        0.0014,
                        white,
                        0.0022,
                        true,
                    );
                    self.patch_full(
                        &flip(s, &pts![(28, 690), (62, 660), (100, 668)]),
                        &flip(s, &pts![(28, 683), (62, 653), (100, 661)]),
                        0.0022,
                        white,
                        true,
                        0.5,
                        6,
                    );
                }
                self.patch_full(
                    &pts![(-90, 662), (0, 648), (90, 662)],
                    &pts![(-90, 655), (0, 641), (90, 655)],
                    0.0022,
                    white,
                    false,
                    0.5,
                    6,
                );
            }
            Top::Duffle => {
                self.shell(cloth);
                self.hood(cloth * 0.95);
                self.patch_full(
                    &pts![(-4, 700), (-6, 480), (-8, 206)],
                    &pts![(9, 700), (10, 480), (12, 206)],
                    0.0024,
                    cloth * 0.93,
                    true,
                    0.8,
                    6,
                );
                for y in [640.0f32, 574.0, 508.0, 430.0] {
                    for d in [5.0f32, -5.0] {
                        self.ink(
                            &pts![(-34, y + d), (0, y + d * 0.4), (38, y + d)],
                            0.0020,
                            rgb(74.0, 50.0, 38.0),
                            0.0060,
                            true,
                        );
                    }
                    let toggle = strand(
                        &[
                            self.on(-14.0, y, 0.0085, true),
                            self.on(0.0, y, 0.0095, true),
                            self.on(14.0, y, 0.0085, true),
                        ],
                        &[(0.0022, 0.0022), (0.0044, 0.0040), (0.0022, 0.0022)],
                        rgb(206.0, 180.0, 140.0),
                        None,
                        12,
                        12,
                        false,
                        |_| Vec3::Z,
                    );
                    self.sew_fabric(toggle);
                }
                self.coat_pockets(dark);
                self.ink(
                    &pts![(-84, 652), (0, 636), (84, 652)],
                    0.0010,
                    dark,
                    0.0022,
                    false,
                );
                self.ink(&pts![(0, 420), (0, 206)], 0.0009, dark, 0.0022, false);
            }
            Top::Trench => {
                self.shell(cloth);
                self.patch(
                    &pts![(-34, 750), (-26, 700), (-1, 640)],
                    &pts![(34, 750), (26, 700), (1, 640)],
                    0.0030,
                    rgb(64.0, 60.0, 62.0),
                );
                self.patch_full(
                    &pts![(-20, 640), (-24, 480), (-28, 206)],
                    &pts![(-14, 640), (-17, 480), (-20, 206)],
                    0.0020,
                    cloth * 0.90,
                    true,
                    0.5,
                    4,
                );
                for s in [-1.0f32, 1.0] {
                    self.patch(
                        &flip(s, &pts![(34, 750), (30, 700), (2, 630)]),
                        &flip(s, &pts![(58, 738), (92, 678), (14, 612)]),
                        0.0054,
                        cloth * 1.05,
                    );
                    self.ink(
                        &flip(s, &pts![(90, 680), (66, 684), (72, 708)]),
                        0.0010,
                        ink_color(),
                        0.0074,
                        true,
                    );
                    for y in [590.0f32, 470.0, 400.0] {
                        self.button(s * 30.0, y, 0.0056, rgb(82.0, 58.0, 44.0));
                    }
                }
                for front in [true, false] {
                    self.patch_full(
                        &pts![(-140, 545), (0, 541), (140, 545)],
                        &pts![(-140, 521), (0, 517), (140, 521)],
                        0.0052,
                        cloth * 0.84,
                        front,
                        1.0,
                        6,
                    );
                }
                self.patch_full(
                    &pts![(-13, 552), (-13, 510)],
                    &pts![(13, 552), (13, 510)],
                    0.0080,
                    rgb(92.0, 66.0, 48.0),
                    true,
                    1.0,
                    16,
                );
                self.patch_full(
                    &pts![(-7, 544), (-7, 518)],
                    &pts![(7, 544), (7, 518)],
                    0.0104,
                    cloth * 0.84,
                    true,
                    0.0,
                    16,
                );
                self.coat_pockets(dark);
                self.patch_full(
                    &pts![(-90, 690), (-60, 640), (0, 626)],
                    &pts![(90, 690), (60, 640), (0, 626)],
                    0.0024,
                    cloth * 0.97,
                    false,
                    1.0,
                    16,
                );
                self.ink(&pts![(0, 480), (0, 206)], 0.0011, dark, 0.0022, false);
            }
            Top::Slipped | Top::Officer | Top::Caped | Top::Longcoat => self.dress_coat(),
            Top::Pinafore => {
                // A bodice in the skirt's own cloth over a shirt.
                let skirt_dark = self.tint.skirt_dark;
                self.shell(self.tint.skirt);
                self.patch_full(
                    &pts![(-62, 744), (-54, 700), (-42, 650)],
                    &pts![(62, 744), (54, 700), (42, 650)],
                    0.0024,
                    cloth,
                    true,
                    1.4,
                    16,
                );
                self.shirt_collar((cloth * 1.03).min(Vec3::splat(0.95)));
                self.bow_tie(red_color() * 1.08);
                for front in [true, false] {
                    self.ink(
                        &pts![(-130, 548), (0, 540), (130, 548)],
                        0.0012,
                        skirt_dark * 0.8,
                        0.0022,
                        front,
                    );
                }
                for x in [-72.0f32, -36.0, 0.0, 36.0, 72.0] {
                    for front in [true, false] {
                        self.ink(
                            &pts![(x * 0.80, 536), (x, 430), (x * 1.40, 208)],
                            0.0012,
                            skirt_dark * 0.9,
                            0.0022,
                            front,
                        );
                    }
                }
                for front in [true, false] {
                    self.ink(
                        &pts![(-160, 232), (0, 229), (160, 232)],
                        0.0024,
                        self.tint.edging,
                        0.0022,
                        front,
                    );
                }
            }
            Top::Sailor | Top::Blazer | Top::Cardigan | Top::Scarf | Top::Vest => {}
        }
    }

    pub(crate) fn neck_band(&mut self, color: V3) {
        let round: Vec<V3> = (0..=24)
            .map(|k| {
                let a = k as f32 / 24.0 * TAU;
                Vec3::new(
                    a.sin() * 0.0470,
                    0.7235 - 0.006 * a.cos(),
                    a.cos() * 0.0455 - 0.005,
                )
            })
            .collect();
        self.sew_plain(strand(
            &round,
            &[(0.0052, 0.0034), (0.0052, 0.0034)],
            color,
            None,
            60,
            12,
            false,
            |p| Vec3::new(p.x, 0.03, p.z),
        ));
    }

    /// Open at the throat unless it is zipped up (`tall`).
    fn ring_collar(&mut self, color: V3, tall: bool) {
        let up = if tall { 0.752f32 } else { 0.742 };
        let front = |zipped: f32, open: f32| if tall { zipped } else { open };
        let m = self.shaded(
            stack(
                &[
                    (0.712, 0.050, front(0.050, 0.030), 0.054),
                    (0.726, 0.044, front(0.046, 0.026), 0.050),
                    (up, 0.0385, front(0.041, 0.022), 0.045),
                    (up + 0.002, 0.034, front(0.036, 0.020), 0.040),
                    (up - 0.004, 0.026, 0.020, 0.032),
                ],
                0.0,
                0.0,
                color,
                5,
                72,
            ),
            |p| 0.92 + 0.10 * (p.x.atan2(p.z) * 18.0).sin().abs(),
        );
        self.sew_plain(m);
    }

    fn open_front(&mut self, inside: V3, edge: V3, bottom: f32) {
        self.patch(
            &pts![
                (-40, 744),
                (-40, 690),
                (-24, 575),
                (-26, 470),
                (-24, bottom)
            ],
            &pts![(40, 744), (40, 690), (24, 575), (26, 470), (24, bottom)],
            0.0022,
            inside,
        );
        for s in [-1.0f32, 1.0] {
            self.patch_full(
                &flip(
                    s,
                    &pts![(38, 740), (38, 690), (23, 575), (25, 470), (23, bottom)],
                ),
                &flip(
                    s,
                    &pts![(47, 740), (47, 690), (32, 575), (34, 470), (32, bottom)],
                ),
                0.0036,
                edge,
                true,
                0.9,
                4,
            );
        }
    }

    fn coat_pockets(&mut self, dark: V3) {
        for s in [-1.0f32, 1.0] {
            self.patch_full(
                &flip(s, &pts![(62, 452), (64, 432)]),
                &flip(s, &pts![(106, 446), (108, 426)]),
                0.0028,
                self.tint.cloth * 0.92,
                true,
                0.9,
                16,
            );
            self.ink(
                &flip(
                    s,
                    &pts![(65, 430), (67, 356), (84, 350), (108, 354), (110, 424)],
                ),
                0.0008,
                dark,
                0.0022,
                true,
            );
            self.ink(
                &flip(s, &pts![(86, 620), (92, 580), (84, 540)]),
                0.0010,
                dark,
                0.0022,
                true,
            );
        }
    }

    fn bow_tie(&mut self, color: V3) {
        self.loose_fn = Some(self.hang(660.0, 590.0));
        for s in [-1.0f32, 1.0] {
            self.patch(
                &flip(s, &pts![(3, 686), (24, 698), (42, 700)]),
                &flip(s, &pts![(3, 670), (24, 654), (42, 652)]),
                0.0115,
                color,
            );
            self.patch(
                &flip(s, &pts![(1, 672), (10, 640), (14, 604)]),
                &flip(s, &pts![(9, 674), (24, 642), (30, 612)]),
                0.0098,
                color * 0.86,
            );
            self.ink(
                &flip(s, &pts![(8, 679), (20, 684), (30, 682)]),
                0.0009,
                color * 0.5,
                0.0135,
                true,
            );
        }
        self.patch(
            &pts![(-7, 688), (-7, 668)],
            &pts![(7, 688), (7, 668)],
            0.0135,
            color * 1.1,
        );
        self.loose_fn = None;
    }

    /// A hood lying on her back, its edges coming round to the front.
    pub(crate) fn hood(&mut self, color: V3) {
        for s in [-1.0f32, 1.0] {
            self.thick = true;
            self.sew_plain(strand(
                &[
                    Vec3::new(s * 0.008, 0.676, 0.076),
                    Vec3::new(s * 0.036, 0.702, 0.060),
                    Vec3::new(s * 0.062, 0.730, 0.030),
                    Vec3::new(s * 0.062, 0.738, -0.030),
                    Vec3::new(s * 0.020, 0.730, -0.066),
                ],
                &[
                    (0.006, 0.004),
                    (0.014, 0.007),
                    (0.018, 0.009),
                    (0.018, 0.010),
                    (0.014, 0.010),
                ],
                color * 0.98,
                None,
                30,
                12,
                false,
                |p| Vec3::new(p.x, 0.05, p.z + 0.01),
            ));
            self.thick = false;
        }
        self.hood_back(color);
    }

    // MARK: Trousers and shorts

    pub(crate) fn build_trousers(&mut self) {
        let (plain, line) = (MaterialKind::Plain, MaterialKind::Line);
        let cloth = self.tint.skirt;
        let dark = self.tint.skirt_dark;
        let long = self.style.bottom == Bottom::Trousers;
        let long_top = self.style.top.long_top();
        let print = self.style.bottom_pattern;
        let dyed = |mut m: Mesh, x: f32, round: f32| {
            for (p, c) in m.points.iter().zip(m.colors.iter_mut()) {
                *c = print.on(*c, (p.x - x).atan2(p.z) * round, p.y);
            }
            m
        };
        // Loose and plain round the hips.
        let mut seat = vec![
            (0.488f32, 0.080f32, 0.070f32, 0.070f32),
            (0.490, 0.0955, 0.083, 0.083),
            (0.50, 0.095, 0.083, 0.083),
        ];
        if long_top {
            seat.extend([(0.545, 0.086, 0.076, 0.076), (0.575, 0.080, 0.070, 0.070)]);
        } else {
            seat.extend([
                (0.545, 0.089, 0.081, 0.081),
                (0.578, 0.0835, 0.0775, 0.0775),
                (0.605, 0.0785, 0.0735, 0.0735),
            ]);
        }
        let round = |p: V3| 1.04 - 0.14 * smooth(0.05, 0.10, p.x.abs());
        let m = self.shaded(dyed(stack(&seat, 0.0, 0.0, cloth, 7, 96), 0.0, 0.09), round);
        self.attach(m, self.hips, plain, Some(line));
        // The seat draws up on a chair (see `set_skirt`), so it rests on the cushion.
        let under = stack(
            &[
                (0.372, 0.030, 0.026, 0.026),
                (0.380, 0.074, 0.056, 0.056),
                (0.400, 0.094, 0.072, 0.072),
                (0.45, 0.099, 0.082, 0.082),
                (0.498, 0.095, 0.083, 0.083),
            ],
            0.0,
            0.0,
            cloth,
            7,
            96,
        );
        let m = self.shaded(dyed(under, 0.0, 0.09), round);
        self.attach(m, self.lining, plain, None);
        if !long_top {
            self.attach(
                stack(
                    &[
                        (0.576, 0.085, 0.0795, 0.0795),
                        (0.579, 0.0865, 0.081, 0.081),
                        (0.603, 0.0815, 0.0765, 0.0765),
                        (0.606, 0.079, 0.074, 0.074),
                    ],
                    0.0,
                    0.0,
                    cloth * 1.22,
                    5,
                    64,
                ),
                self.hips,
                plain,
                Some(line),
            );
        }
        for i in 0..2 {
            let s = if i == 0 { -1.0f32 } else { 1.0 };
            let x = s * 0.046;
            let (thigh, shin) = (self.thigh[i], self.shin[i]);
            let shade = |p: V3| {
                (1.05 - 0.17 * smooth(0.010, 0.040, (p.x - x).abs()))
                    * (1.0
                        + 0.05
                            * (p.y * 120.0 + p.z * 40.0).sin()
                            * smooth(0.06, 0.0, (p.y - 0.225).abs()))
            };
            let mut upper: Vec<(f32, f32, f32, f32)> = if long {
                vec![
                    (0.186, 0.014, 0.014, 0.014),
                    (0.200, 0.0320, 0.0350, 0.0350),
                    (0.235, 0.0345, 0.0385, 0.0385),
                ]
            } else {
                vec![
                    (0.262, 0.034, 0.037, 0.037),
                    (0.266, 0.0425, 0.0465, 0.0465),
                ]
            };
            upper.extend([
                (0.31, 0.0420, 0.0460, 0.0460),
                (0.37, 0.0450, 0.0500, 0.0500),
                (0.42, 0.0420, 0.0480, 0.0480),
                (0.462, 0.018, 0.022, 0.022),
            ]);
            let m = self.shaded(dyed(stack(&upper, x, -0.003, cloth, 7, 56), x, 0.04), shade);
            self.attach(m, thigh, plain, Some(line));
            if long {
                let lower = stack(
                    &[
                        (0.052, 0.0270, 0.0300, 0.0300),
                        (0.055, 0.0320, 0.0360, 0.0360),
                        (0.075, 0.0330, 0.0365, 0.0370),
                        (0.14, 0.0325, 0.0355, 0.0375),
                        (0.200, 0.0335, 0.0370, 0.0375),
                        (0.235, 0.0340, 0.0375, 0.0380),
                        (0.256, 0.024, 0.026, 0.026),
                        (0.266, 0.010, 0.011, 0.011),
                    ],
                    x,
                    -0.006,
                    cloth,
                    7,
                    56,
                );
                let m = self.shaded(dyed(lower, x, 0.04), shade);
                self.attach(m, shin, plain, Some(line));
                for (y, d) in [(0.094f32, 1.0f32), (0.080, -1.0), (0.232, 1.0)] {
                    self.crease(
                        &[
                            Vec3::new(x - 0.018, y + 0.004 * d, 0.0255),
                            Vec3::new(x - 0.002, y - 0.002, 0.0318),
                            Vec3::new(x + 0.015, y + 0.003 * d, 0.0270),
                        ],
                        0.0011,
                        dark,
                        shin,
                        None,
                        |_| Vec3::Z,
                    );
                }
            }
            self.boot_shaft(s, x, shin, 1.0);
            // It would stand off a man's leaner legs.
            if !self.man() {
                self.crease(
                    &[
                        Vec3::new(x + s * 0.0405, 0.400, 0.010),
                        Vec3::new(x + s * 0.0445, 0.340, 0.004),
                        Vec3::new(x + s * 0.0435, if long { 0.250 } else { 0.275 }, 0.0),
                    ],
                    0.0011,
                    dark,
                    thigh,
                    None,
                    |_| Vec3::new(s, 0.0, 0.0),
                );
            }
        }
    }

    // MARK: Shoes

    /// What the shoe adds to the plain upper and sole: canvas detail, or the shaft of a boot.
    /// `shoe` lofts rows of (z, half-width, bottom, top) and `over` finds a point on the shoe's skin,
    /// both as in `build_legs`. Returns true for canvas shoes, which have none of the loafer's strap,
    /// seam, shine and collar (Swift's `continue`).
    #[allow(clippy::too_many_arguments)]
    pub(crate) fn dress_shoe(
        &mut self,
        s: f32,
        x: f32,
        foot: usize,
        shin: usize,
        shoe: impl Fn(&[(f32, f32, f32, f32)], V3) -> Mesh,
        over: impl Fn(f32, f32, f32) -> V3,
    ) -> bool {
        let plain = MaterialKind::Plain;
        let (color, sole) = (self.tint.shoe, self.tint.sole);
        if self.style.shoes == Shoes::Canvas {
            // Canvas shoes: a pale toe cap and laces.
            let up = |p: V3| Vec3::new((p.x - x) * 0.8, 0.03, 0.016);
            self.attach(
                shoe(
                    &[
                        (0.040, 0.0335, 0.006, 0.030),
                        (0.052, 0.0338, 0.006, 0.0375),
                        (0.066, 0.0312, 0.006, 0.0362),
                        (0.081, 0.0212, 0.006, 0.0272),
                        (0.088, 0.007, 0.010, 0.019),
                    ],
                    sole,
                ),
                foot,
                plain,
                Some(MaterialKind::Fine),
            );
            for z in [0.004f32, 0.014, 0.024, 0.034] {
                let lace = [-0.34f32, -0.12, 0.12, 0.34].map(|u| over(u, z + u * 0.012, 0.0022));
                self.crease(&lace, 0.0022, sole, foot, None, up);
            }
            for e in [-1.0f32, 1.0] {
                let bow = [
                    over(0.0, 0.000, 0.004),
                    over(e * 0.30, 0.008, 0.007),
                    over(e * 0.52, 0.002, 0.004),
                    over(e * 0.62, -0.008, 0.003),
                ];
                self.crease(&bow, 0.0020, sole, foot, None, up);
            }
            self.attach(
                stack(
                    &[
                        (0.060, 0.0190, 0.022, 0.022),
                        (0.067, 0.0225, 0.026, 0.025),
                        (0.073, 0.0200, 0.023, 0.022),
                    ],
                    x,
                    -0.008,
                    color * 0.84,
                    5,
                    28,
                ),
                foot,
                plain,
                Some(MaterialKind::Fine),
            );
            return true;
        }
        // Over trousers, `build_trousers` puts the tall shafts on and hides the soft ones.
        if self.style.bottom == Bottom::Trousers {
            return false;
        }
        self.boot_shaft(s, x, shin, 0.82);
        if self.style.shoes == Shoes::Boots {
            // A soft shaft up to the calf, with a stitched top edge.
            let shaft = self.shaded(
                stack(
                    &[
                        (0.052, 0.0215, 0.026, 0.026),
                        (0.075, 0.0262, 0.0305, 0.0305),
                        (0.105, 0.0272, 0.0315, 0.0325),
                        (0.140, 0.0290, 0.0330, 0.0370),
                        (0.146, 0.0300, 0.0340, 0.0382),
                        (0.149, 0.0255, 0.0290, 0.0335),
                    ],
                    x,
                    -0.006,
                    color,
                    6,
                    40,
                ),
                |p| 1.06 - 0.20 * smooth(0.008, 0.028, (p.x - x).abs()),
            );
            self.attach(shaft, shin, plain, Some(MaterialKind::Line));
            let fold = |at: [(f32, f32); 3], wide: f32, deep: f32| {
                at.map(|(y, dx)| {
                    let u = dx / wide;
                    Vec3::new(x + dx, y, -0.006 + deep * (1.0 - u * u).sqrt() + 0.0012)
                })
            };
            self.crease(
                &fold(
                    [(0.104, -0.014), (0.098, -0.002), (0.103, 0.012)],
                    0.0272,
                    0.0318,
                ),
                0.0012,
                color * 0.60,
                shin,
                None,
                |_| Vec3::Z,
            );
            self.crease(
                &fold(
                    [(0.088, 0.013), (0.083, 0.002), (0.087, -0.011)],
                    0.0265,
                    0.0308,
                ),
                0.0011,
                color * 0.60,
                shin,
                None,
                |_| Vec3::Z,
            );
        }
        false
    }

    // MARK: Accessories

    pub(crate) fn build_accessories(&mut self) {
        let color = self.tint.extra;
        let dark = color * 0.62;
        if self.style.apron && self.style.top.long_top() {
            self.build_apron(color);
        }
        if self.style.scarf {
            self.build_scarf(color, dark);
        }
        if self.style.glasses {
            self.build_glasses();
        }
        self.build_headwear(color, dark);
    }

    fn build_apron(&mut self, color: V3) {
        let low = if self.style.top.coat() {
            240.0f32
        } else {
            404.0
        };
        self.patch_full(
            &pts![(-38, 668), (-42, 600), (-58, 548), (-88, 520), (-94, low)],
            &pts![(38, 668), (42, 600), (58, 548), (88, 520), (94, low)],
            0.0110,
            color,
            true,
            1.7,
            28,
        );
        self.patch_full(
            &pts![(-34, 500), (-34, 446)],
            &pts![(34, 500), (34, 446)],
            0.0135,
            color * 0.94,
            true,
            0.9,
            16,
        );
        for s in [-1.0f32, 1.0] {
            self.patch_full(
                &flip(s, &pts![(28, 664), (44, 716)]),
                &flip(s, &pts![(37, 664), (54, 714)]),
                0.0110,
                color * 0.94,
                true,
                0.8,
                4,
            );
            self.patch_full(
                &flip(s, &pts![(54, 716), (10, 560)]),
                &flip(s, &pts![(44, 718), (0, 560)]),
                0.0070,
                color * 0.94,
                false,
                0.8,
                4,
            );
            self.patch_full(
                &flip(s, &pts![(2, 552), (26, 566), (44, 560)]),
                &flip(s, &pts![(2, 540), (26, 530), (44, 534)]),
                0.0090,
                color,
                false,
                0.9,
                16,
            );
        }
        for front in [true, false] {
            self.patch_full(
                &pts![(-140, 552), (0, 549), (140, 552)],
                &pts![(-140, 540), (0, 537), (140, 540)],
                if front { 0.0125 } else { 0.0066 },
                color * 0.92,
                front,
                0.8,
                4,
            );
        }
    }

    fn build_scarf(&mut self, color: V3, dark: V3) {
        for (y, w, r) in [(0.722f32, 0.066f32, 0.0145f32), (0.739, 0.057, 0.0130)] {
            let round: Vec<V3> = (0..=20)
                .map(|k| {
                    let a = k as f32 / 20.0 * TAU;
                    Vec3::new(
                        a.sin() * w,
                        y - 0.010 * a.cos(),
                        a.cos() * (w - 0.004) - 0.004,
                    )
                })
                .collect();
            let m = self.shaded(
                strand(
                    &round,
                    &[(r, 0.0115), (r, 0.0115)],
                    color,
                    None,
                    64,
                    18,
                    false,
                    |p| Vec3::new(p.x, 0.0, p.z),
                ),
                |p| 0.96 + 0.10 * (p.x.atan2(p.z) * 9.0 + p.y * 160.0).sin(),
            );
            self.thick = true;
            self.sew_plain(m);
            self.thick = false;
        }
        self.loose_fn = Some(self.hang(690.0, 540.0));
        self.patch(
            &pts![(8, 716), (8, 640), (4, 566)],
            &pts![(40, 716), (42, 640), (40, 566)],
            0.0190,
            color,
        );
        for x in strides(6.0, 38.0, 6.4, true) {
            self.ink(&pts![(x, 566), (x, 552)], 0.0018, color * 0.9, 0.0200, true);
        }
        for y in [600.0f32, 588.0] {
            self.ink(&pts![(6, y), (39, y)], 0.0013, dark, 0.0215, true);
        }
        self.loose_fn = None;
    }

    fn build_glasses(&mut self) {
        if self.style.shades {
            self.lenses();
        }
        let plain = MaterialKind::Plain;
        let frame = rgb(46.0, 40.0, 44.0);
        let wire = [(0.0013f32, 0.0013f32), (0.0013, 0.0013)];
        let seat = |x: f32, y: f32| Vec3::new(x, y, 0.1000 - (x.abs() - 0.018) * 0.52);
        for s in [-1.0f32, 1.0] {
            let rim: Vec<V3> = (0..=20)
                .map(|k| {
                    let a = k as f32 / 20.0 * TAU;
                    seat(s * 0.0430 + a.sin() * 0.0250, 0.8500 + a.cos() * 0.0215)
                })
                .collect();
            self.attach(
                strand(&rim, &wire, frame, None, 48, 8, false, |_| Vec3::Z),
                self.head,
                plain,
                None,
            );
            let arm = [
                seat(s * 0.068, 0.852),
                Vec3::new(s * 0.0835, 0.853, 0.045),
                Vec3::new(s * 0.086, 0.850, -0.020),
            ];
            self.attach(
                strand(&arm, &wire, frame, None, 14, 8, false, |_| Vec3::Y),
                self.head,
                plain,
                None,
            );
        }
        let bridge = [
            seat(-0.018, 0.852),
            Vec3::new(0.0, 0.8555, 0.1035),
            seat(0.018, 0.852),
        ];
        self.attach(
            strand(&bridge, &wire, frame, None, 12, 8, false, |_| Vec3::Y),
            self.head,
            plain,
            None,
        );
    }

    /// Headphones, over her hair from ear to ear, or behind her neck when a hat is in the way.
    ///
    /// Drawn straight into `draw_parts` as Swift does: not slimmed by `attach`, and never bound to the
    /// skeleton. They hang on `phones` and hide with it.
    pub(crate) fn build_phones(&mut self) {
        let c = SKULL;
        let over = matches!(
            self.style.headwear,
            Headwear::None | Headwear::Clip | Headwear::Bow | Headwear::Headband
        );
        let shell = rgb(236.0, 230.0, 220.0);
        let band = rgb(70.0, 66.0, 78.0);
        let pad = rgb(58.0, 54.0, 64.0);
        let extra = self.tint.extra;
        let (y, x) = (0.868f32, 0.119f32);
        let (high, back) = (self.skull_height(), self.skull_back());
        let path: Vec<V3> = (0..=18)
            .map(|k| {
                let a = mix(-FRAC_PI_2, FRAC_PI_2, k as f32 / 18.0);
                if over {
                    Vec3::new(a.sin() * x, y + a.cos() * (c.y + high + 0.012 - y), c.z)
                } else {
                    Vec3::new(
                        a.sin() * x,
                        y - a.cos() * 0.075,
                        c.z - a.cos() * (back + 0.030),
                    )
                }
            })
            .collect();
        let mut whole = Mesh::default();
        whole.add(&strand(
            &path,
            &[(0.0110, 0.0046), (0.0140, 0.0056), (0.0110, 0.0046)],
            band,
            None,
            60,
            16,
            false,
            |p| p - Vec3::new(0.0, if over { y } else { p.y }, c.z),
        ));
        for s in [-1.0f32, 1.0] {
            let disc = |rows: &[(f32, f32, V3)]| {
                let rings: Vec<Ring> = rows
                    .iter()
                    .map(|&(d, r, color)| Ring {
                        c: Vec3::new(s * (x + d), y, c.z),
                        side: Vec3::Z,
                        out: Vec3::Y,
                        w: r * 0.92,
                        front: r,
                        back: r,
                        color,
                    })
                    .collect();
                skin_rings(&rings, 36, |_, _| 1.0)
            };
            whole.add(&disc(&[
                (-0.020, 0.026, pad),
                (-0.018, 0.033, pad),
                (-0.006, 0.035, pad),
                (-0.004, 0.032, pad),
            ]));
            whole.add(&disc(&[
                (-0.005, 0.030, shell),
                (-0.003, 0.034, shell),
                (0.008, 0.033, shell),
                (0.014, 0.027, shell),
                (0.016, 0.019, extra),
                (0.018, 0.017, extra),
                (0.019, 0.010, extra),
            ]));
        }
        let origin = Vec3::new(0.0, 0.755, 0.0) * self.slim;
        for material in [MaterialKind::Plain, MaterialKind::Line] {
            self.draw_parts.push(DrawPart {
                node: self.phones,
                material,
                mesh: BuiltMesh::from_mesh(&whole, origin),
                skinned: false,
            });
        }
        self.graph.nodes[self.phones].hidden = true;
    }

    /// Joins a piece to the head in the plain material, with its outline.
    fn wear(&mut self, m: Mesh) {
        self.attach(m, self.head, MaterialKind::Plain, Some(MaterialKind::Line));
    }

    fn build_headwear(&mut self, color: V3, dark: V3) {
        let c = SKULL;
        let (ahead, behind, high) = (self.skull_front(), self.skull_back(), self.skull_height());
        let depth = |a: f32| if a.cos() > 0.0 { ahead } else { behind };
        // Shaped like her hair from a height up, standing `off` it.
        let dome = |from: f32, off: f32, color: V3, taller: f32| {
            let rows = 26;
            let h = high + off + taller;
            let a0 = ((from - c.y) / h).asin();
            let mut rings = vec![Ring {
                c: Vec3::new(0.0, from + 0.002, c.z),
                side: Vec3::X,
                out: Vec3::Z,
                w: 0.085,
                front: 0.085,
                back: 0.085,
                color: color * 0.5,
            }];
            for i in 0..=rows {
                let a = mix(a0, FRAC_PI_2, i as f32 / rows as f32);
                let s = a.cos().max(0.004);
                rings.push(Ring {
                    c: Vec3::new(0.0, c.y + h * a.sin(), c.z),
                    side: Vec3::X,
                    out: Vec3::Z,
                    w: (0.109 + off) * s,
                    front: (ahead + off) * s,
                    back: (behind + off) * s,
                    color,
                });
            }
            skin_rings(&rings, 96, |_, _| 1.0)
        };
        let ring = |y: f32, off: f32, size: (f32, f32), color: V3| {
            let v = (y - c.y) / (high + off);
            let s = (1.0 - v * v).max(0.1).sqrt();
            let round: Vec<V3> = (0..=28)
                .map(|k| {
                    let a = k as f32 / 28.0 * TAU;
                    Vec3::new(
                        a.sin() * (0.109 + off) * s,
                        y,
                        c.z + a.cos() * (depth(a) + off) * s,
                    )
                })
                .collect();
            strand(&round, &[size, size], color, None, 90, 14, false, |p| {
                Vec3::new(p.x, 0.0, p.z - c.z)
            })
        };
        match self.style.headwear {
            Headwear::None => {}
            Headwear::Beanie => {
                let m = self.shaded(dome(0.925, 0.021, color, 0.012), |p| {
                    0.92 + 0.13 * (p.x.atan2(p.z) * 16.0).sin().abs()
                });
                self.wear(m);
                let m = self.shaded(ring(0.928, 0.023, (0.0190, 0.0075), color * 0.92), |p| {
                    0.90 + 0.15 * (p.x.atan2(p.z) * 24.0).sin().abs()
                });
                self.wear(m);
                let m = self.shaded(
                    ball(
                        Vec3::new(0.0, 1.040, c.z),
                        Vec3::new(0.030, 0.028, 0.030),
                        (color * 1.18).min(Vec3::splat(0.94)),
                    ),
                    |p| 0.92 + 0.12 * (p.x * 420.0).sin() * (p.y * 400.0).sin(),
                );
                self.wear(m);
            }
            Headwear::Cap => {
                self.wear(dome(0.930, 0.024, color, 0.0));
                let mut peak = ball(Vec3::ZERO, Vec3::new(0.090, 0.0058, 0.088), color * 0.86);
                let tip = Quat::from_axis_angle(Vec3::X, 0.20);
                for q in &mut peak.points {
                    let p = tip * *q;
                    *q = p + Vec3::new(0.0, 0.930 - 0.18 * p.x * p.x / 0.083, 0.139);
                }
                self.wear(peak);
                self.wear(ball(
                    Vec3::new(0.0, c.y + high + 0.0245, c.z),
                    Vec3::new(0.008, 0.005, 0.008),
                    dark,
                ));
                for k in 0..6 {
                    let a = k as f32 / 6.0 * TAU + 0.52;
                    let seam: Vec<V3> = (0..=6)
                        .map(|k| {
                            let e = mix(0.42, 1.50, k as f32 / 6.0);
                            let s = e.cos();
                            Vec3::new(
                                a.sin() * (0.109 + 0.0248) * s,
                                c.y + (high + 0.0248) * e.sin(),
                                c.z + a.cos() * (depth(a) + 0.0248) * s,
                            )
                        })
                        .collect();
                    self.crease(&seam, 0.0011, dark, self.head, None, |p| p - c);
                }
            }
            Headwear::Beret => {
                // The crown under the puff, so no hair shows between it and the band.
                self.wear(dome(0.960, 0.015, color * 0.88, 0.0));
                let mut puff = ball(Vec3::ZERO, Vec3::new(0.138, 0.038, 0.134), color);
                let lean =
                    Quat::from_axis_angle(Vec3::Z, -0.20) * Quat::from_axis_angle(Vec3::X, -0.10);
                for p in &mut puff.points {
                    *p = lean * *p + Vec3::new(0.010, 0.988, c.z);
                }
                self.wear(puff);
                self.wear(ring(0.962, 0.014, (0.0070, 0.0050), color * 0.80));
                self.wear(strand(
                    &[Vec3::new(0.018, 1.022, c.z), Vec3::new(0.022, 1.040, c.z)],
                    &[(0.0034, 0.0034), (0.0024, 0.0024)],
                    dark,
                    None,
                    6,
                    10,
                    false,
                    |_| Vec3::Z,
                ));
            }
            Headwear::Witch => {
                let mut brim = ball(Vec3::ZERO, Vec3::new(0.215, 0.0060, 0.205), color);
                for p in &mut brim.points {
                    *p = Vec3::new(
                        p.x,
                        p.y + 0.952 - 0.55 * (p.x * p.x) + 0.25 * p.z * p.z,
                        p.z + c.z,
                    );
                }
                self.wear(brim);
                self.wear(strand(
                    &[
                        Vec3::new(0.0, 0.948, c.z),
                        Vec3::new(0.0, 1.020, c.z - 0.004),
                        Vec3::new(0.006, 1.095, c.z - 0.020),
                        Vec3::new(0.030, 1.155, c.z - 0.040),
                        Vec3::new(0.072, 1.180, c.z - 0.056),
                    ],
                    &[
                        (0.114, 0.118),
                        (0.083, 0.085),
                        (0.052, 0.052),
                        (0.026, 0.026),
                        (0.003, 0.003),
                    ],
                    color,
                    None,
                    40,
                    48,
                    false,
                    |_| Vec3::Z,
                ));
                self.wear(strand(
                    &[
                        Vec3::new(0.0, 0.957, c.z),
                        Vec3::new(0.0, 0.968, c.z),
                        Vec3::new(0.0, 0.979, c.z - 0.001),
                    ],
                    &[(0.1150, 0.1190), (0.1105, 0.1145), (0.1055, 0.1090)],
                    rgb(112.0, 86.0, 132.0),
                    None,
                    8,
                    48,
                    false,
                    |_| Vec3::Z,
                ));
            }
            Headwear::Headband => {
                // Over the top from ear to ear.
                let path: Vec<V3> = (0..=16)
                    .map(|k| {
                        let a = mix(-1.42, 1.42, k as f32 / 16.0);
                        Vec3::new(
                            a.sin() * (0.109 + 0.007),
                            c.y + a.cos() * (high + 0.006),
                            c.z + 0.030 - 0.020 * a.sin().abs(),
                        )
                    })
                    .collect();
                self.wear(strand(
                    &path,
                    &[(0.0100, 0.0036), (0.0120, 0.0040), (0.0100, 0.0036)],
                    color,
                    None,
                    60,
                    14,
                    false,
                    |p| Vec3::new(p.x, p.y - c.y, 0.0),
                ));
            }
            Headwear::Clip => {
                // Two slides above her left temple, and a small ribbon behind them.
                let spot = |turn: f32, y: f32, off: f32| {
                    let v = (y - c.y) / (high + 0.012);
                    let r = (1.0 - v * v).max(0.1).sqrt() * (1.0 - 0.06 * smooth(0.93, 0.89, y));
                    Vec3::new(
                        turn.sin() * (0.114 + off) * r,
                        y,
                        c.z + turn.cos() * (ahead + 0.014 + off) * r,
                    )
                };
                for (y, down) in [(0.932f32, 0.0f32), (0.914, 0.001)] {
                    let slide: Vec<V3> = (0..=6)
                        .map(|k| {
                            let f = k as f32 / 6.0;
                            spot(0.52 + f * 0.44, y - f * 0.012 + down, 0.0)
                        })
                        .collect();
                    self.wear(strand(
                        &slide,
                        &[(0.0034, 0.0024), (0.0036, 0.0026), (0.0034, 0.0024)],
                        rgb(66.0, 62.0, 68.0),
                        None,
                        20,
                        12,
                        false,
                        |p| p - c,
                    ));
                }
                let at = spot(1.06, 0.893, 0.004);
                let away = Vec3::new(at.x, 0.0, at.z - c.z).normalize();
                let side = Vec3::Y.cross(away).normalize();
                let up = |y: f32| Vec3::new(0.0, y, 0.0);
                for s in [-1.0f32, 1.0] {
                    self.wear(strand(
                        &[
                            at,
                            at + side * s * 0.018 + up(0.010) + away * 0.004,
                            at + side * s * 0.038 + up(0.012),
                        ],
                        &[(0.004, 0.004), (0.013, 0.008), (0.017, 0.004)],
                        color,
                        None,
                        18,
                        18,
                        false,
                        |_| away,
                    ));
                    self.wear(strand(
                        &[
                            at,
                            at + side * s * 0.008 + up(-0.024) + away * 0.004,
                            at + side * s * 0.016 + up(-0.050) + away * 0.004,
                        ],
                        &[(0.004, 0.003), (0.0065, 0.0028), (0.0085, 0.0024)],
                        color * 0.88,
                        None,
                        14,
                        12,
                        false,
                        |_| away,
                    ));
                }
                self.wear(ball(
                    at + away * 0.004,
                    Vec3::new(0.0075, 0.0085, 0.0075),
                    color * 0.9,
                ));
            }
            Headwear::Bow => {
                let at = Vec3::new(0.066, 0.984, c.z + 0.050);
                for s in [-1.0f32, 1.0] {
                    self.wear(strand(
                        &[
                            at,
                            at + Vec3::new(s * 0.036, 0.018 - s * 0.012, 0.004),
                            at + Vec3::new(s * 0.078, 0.020 - s * 0.030, -0.008),
                        ],
                        &[(0.008, 0.008), (0.028, 0.016), (0.037, 0.006)],
                        color,
                        None,
                        18,
                        18,
                        false,
                        |_| Vec3::Z,
                    ));
                }
                self.wear(ball(
                    at + Vec3::new(0.0, 0.0, 0.004),
                    Vec3::new(0.0140, 0.0160, 0.0140),
                    color * 0.86,
                ));
            }
        }
    }
}
