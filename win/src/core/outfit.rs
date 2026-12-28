//! The other four outfits, traced from the character sheet (port of `mac/Sources/Outfit.swift`).
//! Positions are the sheet's own, in thousandths of its figures' height.

use std::f32::consts::{PI, TAU};

use glam::{Vec2, Vec3};

use crate::core::body::{Body, LooseFn, MaterialKind, ink_color, skin_color};
use crate::core::mesh::{Mesh, V3, ball, curve, mix, rgb, smooth, stack, strand};
use crate::core::style::{Bottom, Legwear, Pattern, Top};

/// Points of a line on the sheet, written as in Swift: whole numbers are fine.
macro_rules! pts {
    ($(($x:expr, $y:expr)),* $(,)?) => { [$(($x as f32, $y as f32)),*] };
}
pub(crate) use pts;

fn shirt_tone() -> V3 {
    rgb(212.0, 205.0, 196.0)
}
fn gold_tone() -> V3 {
    rgb(196.0, 178.0, 122.0)
}
fn tie_tone() -> V3 {
    rgb(48.0, 48.0, 52.0)
}
fn scuff_tone() -> V3 {
    rgb(96.0, 84.0, 76.0)
}
/// Skin in the shade of a collar.
pub(crate) fn throat_skin() -> V3 {
    skin_color() * Vec3::new(0.95, 0.91, 0.90)
}

/// The same line on the other side of the body when `s` is -1.
pub(crate) fn flip(s: f32, l: &[(f32, f32)]) -> Vec<(f32, f32)> {
    l.iter().map(|&(x, y)| (s * x, y)).collect()
}

/// Swift's `stride(from:to:by:)`, or `stride(from:through:by:)` when `through` is set.
pub(crate) fn strides(from: f32, to: f32, by: f32, through: bool) -> Vec<f32> {
    let mut out = Vec::new();
    let mut i = 0;
    loop {
        let v = (i as f32).mul_add(by, from);
        let past = if by > 0.0 { v > to } else { v < to };
        if past || (v == to && !through) {
            return out;
        }
        out.push(v);
        i += 1;
    }
}

impl Body {
    // MARK: Drawing helpers

    fn fit_sheet(&self, p: (f32, f32)) -> (f32, f32) {
        // Her chest is a little longer than the sheet's.
        let y = p.1 / 1000.0;
        let top = if matches!(
            self.style.top,
            Top::Cardigan | Top::Vest | Top::Shirt | Top::Pinafore
        ) {
            0.763
        } else {
            1.0
        };
        let h = if y > 0.545 {
            (0.545 + (y - 0.545) * self.stretch / 1.07).min(top)
        } else {
            y
        };
        (p.0 * 0.88, (h + 0.010) * 1025.0)
    }

    /// Sews a piece onto the chest in the top's own material, with its outline.
    pub(crate) fn sew_fabric(&mut self, m: Mesh) {
        let (fabric, edge) = (self.fabric(), self.fabric_line());
        self.attach(m, self.chest, fabric, Some(edge));
    }

    /// Sews a piece onto the chest in the plain material, with its outline.
    pub(crate) fn sew_plain(&mut self, m: Mesh) {
        self.attach(m, self.chest, MaterialKind::Plain, Some(MaterialKind::Line));
    }

    /// A piece of cloth between two edges, with an inked border.
    pub(crate) fn patch(&mut self, a: &[(f32, f32)], b: &[(f32, f32)], lift: f32, color: V3) {
        self.patch_full(a, b, lift, color, true, 1.7, 16);
    }

    #[allow(clippy::too_many_arguments)]
    pub(crate) fn patch_full(
        &mut self,
        a: &[(f32, f32)],
        b: &[(f32, f32)],
        lift: f32,
        color: V3,
        front: bool,
        border: f32,
        columns: u32,
    ) {
        let a: Vec<(f32, f32)> = a.iter().map(|&p| self.fit_sheet(p)).collect();
        let b: Vec<(f32, f32)> = b.iter().map(|&p| self.fit_sheet(p)).collect();
        if border > 0.0 {
            let mut p: Vec<Vec2> = a.iter().map(|&(x, y)| Vec2::new(x, y)).collect();
            let mut q: Vec<Vec2> = b.iter().map(|&(x, y)| Vec2::new(x, y)).collect();
            for i in 0..p.len() {
                let d = q[i] - p[i];
                let n = if d.length() > 0.01 {
                    d.normalize()
                } else {
                    Vec2::ZERO
                };
                p[i] -= n * border;
                q[i] += n * border;
            }
            let n = p.len() - 1;
            let along = |d: Vec2| {
                if d.length() > 0.01 {
                    d.normalize() * border
                } else {
                    Vec2::ZERO
                }
            };
            let up = along((p[0] + q[0]) - (p[1] + q[1]));
            let down = along((p[n] + q[n]) - (p[n - 1] + q[n - 1]));
            p[0] += up;
            q[0] += up;
            p[n] += down;
            q[n] += down;
            let p: Vec<(f32, f32)> = p.iter().map(|v| (v.x, v.y)).collect();
            let q: Vec<(f32, f32)> = q.iter().map(|v| (v.x, v.y)).collect();
            self.sheet(&p, &q, lift, 56, columns, front, |_, _| ink_color());
        }
        let above = if border > 0.0 { 0.0010 } else { 0.0 };
        self.sheet(&a, &b, lift + above, 56, columns, front, |_, _| color);
    }

    /// A pen line on the top. Swift's defaults are width 0.0007, `ink_color()`, lift 0.0022, front.
    pub(crate) fn ink(&mut self, l: &[(f32, f32)], w: f32, color: V3, lift: f32, front: bool) {
        let l: Vec<(f32, f32)> = l.iter().map(|&p| self.fit_sheet(p)).collect();
        self.pen(&l, w, lift, color, front);
    }

    pub(crate) fn button(&mut self, x: f32, y: f32, r: f32, color: V3) {
        let p = self.fit_sheet((x, y));
        let c = self.on(p.0, p.1, 0.004, true);
        let tall = if c.y < 0.545 { r / self.hem() } else { r };
        self.sew_fabric(ball(c, Vec3::new(r, tall, 0.0028), color));
    }

    fn throat(&mut self) {
        self.sew_plain(stack(
            &[(0.712, 0.0255, 0.027, 0.029), (0.81, 0.0225, 0.0245, 0.027)],
            0.0,
            0.0,
            skin_color() * Vec3::new(0.92, 0.87, 0.86),
            5,
            28,
        ));
    }

    /// Shirt collar: a band round the neck and two points in front.
    pub(crate) fn shirt_collar(&mut self, color: V3) {
        let mut band = stack(
            &[
                (0.712, 0.046, 0.046, 0.050),
                (0.728, 0.038, 0.040, 0.044),
                (0.737, 0.034, 0.036, 0.040),
                (0.7385, 0.030, 0.031, 0.036),
            ],
            0.0,
            0.0,
            color,
            5,
            48,
        );
        for i in 0..band.points.len() {
            if band.points[i].z > 0.0 && band.points[i].x.abs() < 0.026 {
                band.colors[i] = skin_color() * Vec3::new(0.92, 0.87, 0.86);
            }
        }
        self.sew_plain(band);
        self.patch_full(
            &pts![(-32, 756), (-24, 716), (-1, 682)],
            &pts![(32, 756), (24, 716), (1, 682)],
            0.0040,
            throat_skin(),
            true,
            0.0,
            16,
        );
        for s in [-1.0f32, 1.0] {
            self.patch(
                &flip(s, &pts![(33, 755), (30, 730), (23, 709)]),
                &flip(s, &pts![(48, 748), (58, 720), (65, 690)]),
                0.0085,
                color,
            );
        }
    }

    fn necktie(&mut self, knot: f32, wide: f32, end: f32) {
        // The vest's is tucked in, so it does not swing.
        if self.style.top != Top::Vest {
            self.loose_fn = Some(self.hang(knot - 26.0, end));
        }
        let tie = tie_tone();
        for s in [-1.0f32, 1.0] {
            self.patch_full(
                &flip(s, &pts![(4, knot), (22, knot + 26.0), (36, knot + 40.0)]),
                &flip(
                    s,
                    &pts![(10, knot - 12.0), (30, knot + 10.0), (44, knot + 28.0)],
                ),
                0.0062,
                tie,
                true,
                1.7,
                6,
            );
        }
        let mid = mix(knot - 24.0, end, 0.42);
        self.patch(
            &pts![
                (-7, knot - 24.0),
                (-wide * 0.72, mid),
                (-wide, end + 42.0),
                (-0.5, end)
            ],
            &pts![
                (7, knot - 24.0),
                (wide * 0.72, mid),
                (wide, end + 42.0),
                (0.5, end)
            ],
            0.0066,
            tie,
        );
        self.patch(
            &pts![(-14, knot + 2.0), (-9, knot - 26.0)],
            &pts![(14, knot + 2.0), (9, knot - 26.0)],
            0.0084,
            tie * 1.12,
        );
        self.stripes(knot - 24.0, wide, end);
        self.loose_fn = None;
    }

    /// How freely a tie hangs between two heights on the sheet; assign it to `loose_fn`.
    pub(crate) fn hang(&self, knot: f32, end: f32) -> LooseFn {
        LooseFn {
            knot: self.on(0.0, self.fit_sheet((0.0, knot)).1, 0.0, true).y,
            end: self.on(0.0, self.fit_sheet((0.0, end)).1, 0.0, true).y,
        }
    }

    /// Slanting stripes down a tie.
    fn stripes(&mut self, top: f32, wide: f32, end: f32) {
        let color = match self.style.top {
            Top::Blazer => rgb(142.0, 74.0, 82.0),
            Top::Cardigan => rgb(132.0, 114.0, 140.0),
            _ => rgb(156.0, 142.0, 108.0),
        };
        for y in strides(top - 16.0, end + 40.0, -26.0, false) {
            let t = (top - y) / (top - end - 42.0);
            let w = mix(6.0, wide * 0.90, t) - 1.5;
            for (d, thick) in [(0.0f32, 4.5f32), (-8.0, 1.6)] {
                self.patch_full(
                    &pts![(-w, y + w * 0.35 + d), (0, y + d), (w, y - w * 0.35 + d)],
                    &pts![
                        (-w, y + w * 0.35 + d - thick),
                        (0, y + d - thick),
                        (w, y - w * 0.35 + d - thick)
                    ],
                    0.0086,
                    color,
                    true,
                    0.0,
                    3,
                );
            }
        }
    }

    /// Knitted ribs round the hem.
    pub(crate) fn ribs(&mut self, top: f32, bottom: f32, color: V3) {
        for front in [true, false] {
            for x in strides(-126.0, 126.0, 12.0, true) {
                self.ink(&pts![(x, top), (x, bottom)], 0.0006, color, 0.0012, front);
            }
            self.ink(
                &pts![(-142, top + 5.0), (0, top + 1.0), (142, top + 5.0)],
                0.0009,
                color * 0.8,
                0.0014,
                front,
            );
        }
    }

    /// The top itself.
    pub(crate) fn shell(&mut self, color: V3) {
        let knitted = self.style.top == Top::Sweater;
        let plain = self.style.top_pattern == Pattern::Plain;
        let mut cloth = stack(
            &self.blouse,
            0.0,
            0.0,
            color,
            if plain { 6 } else { 12 },
            if plain && !knitted { 112 } else { 240 },
        );
        let print = if self.style.top == Top::Pinafore {
            self.style.bottom_pattern
        } else {
            self.style.top_pattern
        };
        let hem = self.hem();
        for i in 0..cloth.points.len() {
            let p = cloth.points[i];
            let a = p.x.atan2(p.z);
            let up = if p.y > 0.545 {
                p.y * self.stretch
            } else {
                p.y * hem
            };
            let knit = if knitted {
                0.92 + 0.12 * (a * 26.0 + 0.8 * (p.y * 90.0).sin()).sin().abs()
            } else {
                1.0
            };
            cloth.colors[i] = print.on(color, a * 0.11, up) * knit;
        }
        let m = self.shaded(cloth, |p| {
            (1.04 - 0.13 * smooth(0.055, 0.125, p.x.abs()) - 0.06 * smooth(0.62, 0.70, p.y))
                * self.drape(p, 0.60, 0.44, 0.07)
        });
        self.sew_fabric(m);
    }

    // MARK: The outfits

    /// Everything but `Top::Sailor`, which is `build_torso`'s (Swift's `dress`).
    pub(crate) fn dress_outfit(&mut self) {
        if self.style.top == Top::Sailor {
            return;
        }
        self.throat();
        match self.style.top {
            Top::Sailor => {}
            Top::Blazer => self.dress_blazer(),
            Top::Cardigan => self.dress_cardigan(),
            Top::Scarf => self.dress_tattered_sailor(),
            Top::Vest => self.dress_sweater_vest(),
            _ => self.dress_new(),
        }
    }

    fn dress_blazer(&mut self) {
        let hoodie = rgb(106.0, 102.0, 100.0);
        let top = self.tint.top;
        let (ink, gold) = (ink_color(), gold_tone());
        self.sew_fabric(stack(
            &[
                (0.372, 0.127, 0.116, 0.116),
                (0.376, 0.130, 0.119, 0.119),
                (0.400, 0.127, 0.116, 0.116),
                (0.430, 0.112, 0.104, 0.104),
                (0.440, 0.07, 0.06, 0.06),
            ],
            0.0,
            0.0,
            hoodie,
            5,
            56,
        ));
        self.shell(top);
        self.patch(
            &pts![(-44, 740), (-50, 680), (-46, 560), (-50, 480), (-58, 396)],
            &pts![(44, 740), (50, 680), (46, 560), (50, 480), (58, 396)],
            0.0024,
            hoodie,
        );
        self.patch(
            &pts![(-34, 750), (-20, 712), (-1, 672)],
            &pts![(34, 750), (20, 712), (1, 672)],
            0.0040,
            shirt_tone(),
        );
        self.patch(
            &pts![(-24, 752), (-11, 716), (-1, 692)],
            &pts![(24, 752), (11, 716), (1, 692)],
            0.0056,
            throat_skin(),
        );
        self.ink(&pts![(-1, 455), (0, 400)], 0.0008, ink, 0.0040, true);
        self.loose_fn = Some(self.hang(636.0, 456.0));
        self.patch(
            &pts![(-7, 636), (-14, 575), (-22, 497), (-0.5, 456)],
            &pts![(7, 636), (14, 575), (22, 497), (0.5, 456)],
            0.0050,
            tie_tone(),
        );
        self.patch(
            &pts![(-15, 664), (-9, 634)],
            &pts![(15, 664), (9, 634)],
            0.0068,
            tie_tone() * 1.12,
        );
        self.stripes(636.0, 22.0, 456.0);
        self.loose_fn = None;
        // Breast pocket with a small crest.
        self.patch_full(
            &pts![(70, 612), (71, 604)],
            &pts![(96, 614), (97, 606)],
            0.0030,
            top * 1.30,
            true,
            0.8,
            16,
        );
        self.patch_full(
            &pts![(76, 598), (76, 584), (83.5, 574)],
            &pts![(92, 598), (92, 584), (84.5, 574)],
            0.0030,
            rgb(120.0, 58.0, 66.0),
            true,
            0.9,
            16,
        );
        self.ink(&pts![(84, 595), (84, 580)], 0.0009, gold, 0.0050, true);
        self.ink(&pts![(79, 588), (89, 588)], 0.0009, gold, 0.0050, true);
        for s in [-1.0f32, 1.0] {
            self.patch(
                &flip(s, &pts![(48, 704), (49, 640), (46, 552)]),
                &flip(s, &pts![(70, 704), (90, 656), (48, 550)]),
                0.0046,
                top * 1.16,
            );
            self.ink(
                &flip(s, &pts![(88, 660), (74, 672), (82, 688)]),
                0.0010,
                ink,
                0.0064,
                true,
            );
            self.ink(
                &flip(s, &pts![(34, 690), (37, 640), (35, 592)]),
                0.0014,
                rgb(158.0, 154.0, 150.0),
                0.0046,
                true,
            );
            self.ink(
                &flip(s, &pts![(36, 600), (35, 592), (35, 584)]),
                0.0022,
                rgb(60.0, 56.0, 56.0),
                0.0050,
                true,
            );
            self.patch(
                &flip(s, &pts![(84, 496), (86, 474)]),
                &flip(s, &pts![(118, 490), (118, 468)]),
                0.0024,
                top * 1.08,
            );
            self.ink(
                &flip(s, &pts![(76, 560), (80, 520), (78, 470)]),
                0.0005,
                top * 0.6,
                0.0022,
                true,
            );
            // Hood edges, coming round from the back to meet under the tie.
            self.thick = true;
            self.sew_plain(strand(
                &[
                    Vec3::new(s * 0.010, 0.664, 0.079),
                    Vec3::new(s * 0.040, 0.698, 0.059),
                    Vec3::new(s * 0.066, 0.730, 0.030),
                    Vec3::new(s * 0.062, 0.738, -0.030),
                    Vec3::new(s * 0.020, 0.730, -0.066),
                ],
                &[
                    (0.006, 0.004),
                    (0.015, 0.007),
                    (0.018, 0.009),
                    (0.018, 0.010),
                    (0.014, 0.010),
                ],
                hoodie * 0.96,
                None,
                30,
                12,
                false,
                |p| Vec3::new(p.x, 0.05, p.z + 0.01),
            ));
            self.thick = false;
        }
        for y in [530.0f32, 478.0] {
            self.button(58.0, y, 0.0062, gold);
            self.ink(&pts![(-62, y), (-52, y - 1.0)], 0.0008, ink, 0.0022, true);
        }
        // Hood lying on her back.
        self.hood_back(hoodie);
        self.ink(
            &pts![(0, 625), (0, 540), (0, 446)],
            0.0009,
            ink,
            0.0022,
            false,
        );
        self.patch_full(
            &pts![(-1, 446), (-9, 398)],
            &pts![(1, 446), (9, 398)],
            0.0016,
            rgb(24.0, 22.0, 28.0),
            false,
            0.6,
            16,
        );
        self.ink(
            &pts![(-46, 545), (-10, 532), (36, 542)],
            0.0011,
            top * 0.66,
            0.0022,
            false,
        );
        self.ink(
            &pts![(10, 512), (30, 518), (50, 530)],
            0.0010,
            top * 0.66,
            0.0022,
            false,
        );
    }

    /// The bag of a hood, lying on her back in one piece.
    pub(crate) fn hood_back(&mut self, color: V3) {
        self.thick = true;
        self.sew_plain(stack(
            &[
                (0.618, 0.010, 0.006, 0.016),
                (0.630, 0.036, 0.008, 0.044),
                (0.660, 0.066, 0.010, 0.060),
                (0.690, 0.080, 0.012, 0.062),
                (0.716, 0.070, 0.012, 0.038),
                (0.732, 0.040, 0.010, 0.012),
            ],
            0.0,
            -0.066,
            color,
            5,
            36,
        ));
        self.thick = false;
    }

    fn dress_cardigan(&mut self) {
        let knit = self.tint.top;
        let dark = knit * 0.62;
        let (ink, scuff) = (ink_color(), scuff_tone());
        self.shell(knit);
        self.patch(
            &pts![(-44, 742), (-52, 690), (-39, 575), (-47, 470), (-42, 392)],
            &pts![(44, 742), (52, 690), (39, 575), (47, 470), (42, 392)],
            0.0022,
            rgb(196.0, 187.0, 177.0),
        );
        self.patch_full(
            &pts![(-1, 452), (-20, 384)],
            &pts![(1, 452), (20, 384)],
            0.0040,
            self.tint.skirt,
            true,
            1.2,
            16,
        );
        self.ink(
            &pts![(-30, 650), (-26, 620), (-22, 605)],
            0.0006,
            scuff,
            0.0042,
            true,
        );
        self.ink(
            &pts![(26, 640), (32, 625), (29, 612)],
            0.0006,
            scuff,
            0.0042,
            true,
        );
        for s in [-1.0f32, 1.0] {
            let inner: [(f32, f32); 5] =
                pts![(46, 738), (54, 690), (41, 575), (49, 470), (58, 366)];
            let outer: [(f32, f32); 5] =
                pts![(61, 736), (69, 688), (55, 575), (64, 470), (75, 364)];
            self.patch_full(
                &flip(s, &inner),
                &flip(s, &outer),
                0.0034,
                knit * 0.93,
                true,
                1.7,
                6,
            );
            for y in strides(724.0, 600.0, -11.0, true) {
                let t = (738.0 - y) / (738.0 - 366.0) * 4.0;
                let i = (t as usize).min(3);
                let f = t - i as f32;
                let a = mix(inner[i].0, inner[i + 1].0, f);
                let b = mix(outer[i].0, outer[i + 1].0, f);
                self.ink(
                    &flip(s, &pts![(a + 2.0, y), (b - 2.0, y)]),
                    0.0005,
                    dark,
                    0.0056,
                    true,
                );
            }
            self.patch(
                &flip(s, &pts![(80, 484), (82, 466)]),
                &flip(s, &pts![(114, 480), (114, 462)]),
                0.0022,
                knit * 0.94,
            );
            self.ink(
                &flip(
                    s,
                    &pts![(82, 464), (84, 412), (98, 402), (114, 410), (114, 460)],
                ),
                0.0007,
                dark,
                0.0022,
                true,
            );
            self.ink(
                &flip(s, &pts![(92, 600), (98, 560), (94, 520)]),
                0.0010,
                dark,
                0.0022,
                true,
            );
            self.scuffs(s * 100.0, 690.0, true);
        }
        for (x, across, y) in [
            (49.0f32, 48.0f32, 566.0f32),
            (53.0, 52.0, 508.0),
            (58.0, 57.0, 450.0),
            (66.0, 65.0, 378.0),
        ] {
            self.button(x, y, 0.0050, rgb(70.0, 60.0, 58.0));
            self.ink(
                &pts![(-across - 3.0, y), (-across + 3.0, y)],
                0.0009,
                ink,
                0.0058,
                true,
            );
        }
        self.ribs(396.0, 368.0, dark);
        self.shirt_collar(rgb(206.0, 198.0, 188.0));
        self.necktie(664.0, 23.0, 454.0);
        // Back: a rib round the neck, a deep fold and some honest wear.
        self.neck_ribs(dark);
        self.ink(
            &pts![(-46, 474), (-6, 482), (28, 510), (52, 556)],
            0.0024,
            knit * 0.78,
            0.0022,
            false,
        );
        for (x, y) in pts![
            (-66, 672),
            (52, 666),
            (-36, 600),
            (56, 474),
            (-78, 424),
            (70, 420)
        ] {
            self.scuffs(x, y, false);
        }
    }

    /// Knitted rib round the back of the neck.
    fn neck_ribs(&mut self, dark: V3) {
        self.ink(
            &pts![(-60, 716), (0, 700), (60, 716)],
            0.0009,
            dark,
            0.0022,
            false,
        );
        for x in strides(-48.0, 48.0, 12.0, true) {
            self.ink(&pts![(x, 726), (x, 706)], 0.0005, dark, 0.0022, false);
        }
    }

    /// A few quick scribbles where the wool is worn.
    fn pocket_hatch(&self, x: f32, y: f32, front: bool) -> Mesh {
        let mut m = Mesh::default();
        for k in 0..4 {
            let d = k as f32 * 5.0;
            let a = self.fit_sheet((x + d - 9.0, y + d * 0.4 - 7.0));
            let b = self.fit_sheet((x + d - 2.0, y + d * 0.4 + 8.0));
            m.add(&strand(
                &[
                    self.on(a.0, a.1, 0.0016, front),
                    self.on((a.0 + b.0) / 2.0, (a.1 + b.1) / 2.0, 0.0018, front),
                    self.on(b.0, b.1, 0.0016, front),
                ],
                &[(0.0002, 0.0003), (0.0008, 0.0005), (0.0002, 0.0003)],
                scuff_tone(),
                None,
                6,
                6,
                false,
                |p| Vec3::new(p.x, 0.0, p.z),
            ));
        }
        m
    }

    fn scuffs(&mut self, x: f32, y: f32, front: bool) {
        let m = self.pocket_hatch(x, y, front);
        let fabric = self.fabric();
        self.attach(m, self.chest, fabric, None);
    }

    fn dress_sweater_vest(&mut self) {
        let knit = self.tint.cloth;
        let dark = knit * 0.60;
        self.shell(knit);
        self.patch(
            &pts![(-66, 734), (-60, 686), (-33, 626), (-0.5, 588)],
            &pts![(66, 734), (60, 686), (33, 626), (0.5, 588)],
            0.0022,
            knit * 0.92,
        );
        for s in [-1.0f32, 1.0] {
            for i in 0..11 {
                let t = i as f32 / 10.0;
                let a = curve(
                    &[
                        Vec3::new(50.0, 726.0, 0.0),
                        Vec3::new(47.0, 690.0, 0.0),
                        Vec3::new(24.0, 642.0, 0.0),
                        Vec3::new(3.0, 612.0, 0.0),
                    ],
                    t,
                );
                let b = curve(
                    &[
                        Vec3::new(64.0, 722.0, 0.0),
                        Vec3::new(59.0, 686.0, 0.0),
                        Vec3::new(33.0, 630.0, 0.0),
                        Vec3::new(3.0, 592.0, 0.0),
                    ],
                    t,
                );
                self.ink(
                    &[(s * a.x, a.y), (s * b.x, b.y)],
                    0.0005,
                    dark,
                    0.0044,
                    true,
                );
            }
            self.ink(
                &flip(s, &pts![(84, 560), (88, 520), (84, 480)]),
                0.0010,
                dark,
                0.0022,
                true,
            );
        }
        self.patch(
            &pts![(-51, 740), (-47, 690), (-23, 642), (-0.5, 612)],
            &pts![(51, 740), (47, 690), (23, 642), (0.5, 612)],
            0.0038,
            shirt_tone(),
        );
        // Ribbed armholes. They belong to the vest, so the shirt sleeves move freely inside them.
        let stretch = self.stretch;
        for s in [-1.0f32, 1.0] {
            let hole = |a: f32, out: f32| {
                Vec3::new(
                    s * (0.0810 - 0.0050 * a.cos()),
                    0.689 + a.cos() * (0.0285 + out) / stretch,
                    -0.002 + a.sin() * (0.0315 + out),
                )
            };
            let away = |p: V3| Vec3::new(0.0, (p.y - 0.689) * stretch, p.z + 0.002);
            let round: Vec<V3> = (0..=32)
                .map(|k| hole(PI + k as f32 / 32.0 * TAU, 0.0))
                .collect();
            self.sew_plain(strand(
                &round,
                &[(0.0062, 0.0030), (0.0062, 0.0030)],
                knit * 0.90,
                None,
                64,
                14,
                false,
                away,
            ));
            let side = Vec3::new(0.0046, 0.0, 0.0);
            for k in 0..22 {
                let p = hole((k as f32 + 0.5) / 22.0 * TAU, 0.0033);
                self.crease(
                    &[p - side, p, p + side],
                    0.0006,
                    dark,
                    self.chest,
                    None,
                    away,
                );
            }
        }
        self.ribs(416.0, 390.0, dark);
        // School stripes round the neck and hem.
        let wine = rgb(112.0, 58.0, 62.0);
        let cream = rgb(206.0, 198.0, 178.0);
        for s in [-1.0f32, 1.0] {
            self.ink(
                &flip(s, &pts![(63, 728), (59, 687), (32, 628), (1, 590)]),
                0.0011,
                wine,
                0.0052,
                true,
            );
        }
        for (y, color) in [(0.4365f32, wine), (0.4435, cream)] {
            // Rings, so they run unbroken round her sides.
            let row = |y: f32, out: f32| {
                let i = self
                    .blouse
                    .iter()
                    .position(|r| r.0 > y)
                    .unwrap_or(1)
                    .saturating_sub(1);
                let (a, b) = (self.blouse[i], self.blouse[i + 1]);
                let t = (y - a.0) / (b.0 - a.0);
                (
                    y,
                    mix(a.1, b.1, t) + out,
                    mix(a.2, b.2, t) + out,
                    mix(a.3, b.3, t) + out,
                )
            };
            let rows = [
                row(y - 0.0024, -0.002),
                row(y - 0.0018, 0.0014),
                row(y + 0.0018, 0.0014),
                row(y + 0.0024, -0.002),
            ];
            let fabric = self.fabric();
            self.attach(
                stack(&rows, 0.0, 0.0, color, 3, 112),
                self.chest,
                fabric,
                None,
            );
        }
        self.ink(
            &pts![(-52, 560), (-36, 508), (-8, 474), (26, 474)],
            0.0024,
            knit * 0.76,
            0.0022,
            true,
        );
        for (x, y) in pts![(52, 532), (66, 480), (-76, 470)] {
            self.scuffs(x, y, true);
        }
        self.shirt_collar(rgb(222.0, 216.0, 207.0));
        self.necktie(680.0, 15.0, 616.0);
        self.neck_ribs(dark);
        self.ink(
            &pts![(-46, 494), (-8, 482), (28, 506), (52, 540)],
            0.0024,
            knit * 0.76,
            0.0022,
            false,
        );
    }

    fn dress_tattered_sailor(&mut self) {
        let top = self.tint.top;
        let red = rgb(142.0, 54.0, 60.0);
        let stripe = rgb(136.0, 54.0, 62.0);
        let ink = ink_color();
        let body = self.shaded(stack(&self.blouse, 0.0, 0.0, top, 8, 48), |p| {
            (1.06 - 0.16 * smooth(0.045, 0.092, p.x.abs()) + 0.05 * smooth(0.60, 0.55, p.y))
                * self.drape(p, 0.64, 0.56, 0.07)
        });
        self.sew_plain(body);
        for f in [
            pts![(-90, 640), (-78, 612), (-70, 590)],
            pts![(88, 640), (80, 606), (66, 584)],
            pts![(-60, 548), (-48, 566), (-34, 574)],
        ] {
            self.ink(&f, 0.0011, top * 0.62, 0.0022, true);
        }
        self.patch_full(
            &pts![(-36, 750), (-30, 704)],
            &pts![(36, 750), (30, 704)],
            0.0014,
            skin_color() * Vec3::new(0.96, 0.92, 0.91),
            true,
            0.0,
            16,
        );
        self.ink(
            &pts![(-32, 703), (0, 705), (32, 703)],
            0.0009,
            ink,
            0.0024,
            true,
        );
        for s in [-1.0f32, 1.0] {
            self.patch(
                &flip(s, &pts![(32, 750), (21, 692), (0.5, 641)]),
                &flip(s, &pts![(102, 714), (60, 666), (2, 630)]),
                0.0036,
                top * 0.94,
            );
            for d in [0.0f32, 8.5] {
                let band = pts![
                    (95.0 - d, 716.0 + d * 0.5),
                    (57.0 - d * 0.5, 676.0 + d),
                    (11, 643.0 + d)
                ];
                let edge = |by: f32| -> Vec<(f32, f32)> {
                    band.iter()
                        .map(|&(x, y)| self.fit_sheet((s * (x - 0.9 * by), y + 1.2 * by)))
                        .collect()
                };
                let (a, b) = (edge(1.0), edge(-1.0));
                self.sheet(&a, &b, 0.0062, 56, 3, true, |_, _| stripe);
            }
            // Neckerchief.
            self.loose_fn = Some(self.hang(630.0, 540.0));
            self.patch(
                &flip(s, &pts![(5, 645), (38, 660), (74, 672)]),
                &flip(s, &pts![(7, 625), (34, 634), (66, 648)]),
                0.0072,
                red,
            );
            self.patch(
                &flip(s, &pts![(3, 626), (18, 590), (37, 536)]),
                &flip(s, &pts![(11, 630), (45, 594), (42, 548)]),
                0.0078,
                red * 0.94,
            );
            self.ink(
                &flip(s, &pts![(14, 612), (24, 596), (28, 580)]),
                0.0009,
                red * 0.55,
                0.0096,
                true,
            );
            self.loose_fn = None;
            // Little tears at the hem.
            self.patch_full(
                &flip(s, &pts![(58, 548), (53, 531)]),
                &flip(s, &pts![(60, 548), (67, 531)]),
                0.0014,
                self.tint.skirt_dark,
                true,
                0.8,
                4,
            );
        }
        let k = self.fit_sheet((0.0, 634.0));
        let knot = self.on(k.0, k.1, 0.010, true);
        self.sew_plain(ball(knot, Vec3::new(0.0095, 0.0095, 0.007), red));
        // A short top's fabric is the plain material, as Swift names it here.
        self.scuffs(70.0, 616.0, true);
        self.scuffs(62.0, 604.0, true);
        self.standing_collar(top * 0.94, stripe);
        self.ink(
            &pts![(-20, 560), (14, 566), (40, 590)],
            0.0014,
            top * 0.68,
            0.0022,
            false,
        );
        self.scuffs(-52.0, 640.0, false);
    }

    // MARK: Sleeves and legs

    /// A point on the back of a sailor collar, `out` from its cloth.
    fn collar_point(&self, x: f32, y: f32, out: f32) -> V3 {
        let p = self.surface(x, y, false, 0.0);
        let t = ((COLLAR_HIGH - y) / (COLLAR_HIGH - COLLAR_LOW)).max(0.0);
        let flat = self
            .surface(x * mix(1.0, 0.62, smooth(0.1, 1.0, t)), y, false, 0.0)
            .z;
        let side = if x > 0.0 { 1.0 } else { -1.0 };
        Vec3::new(
            p.x + side * 0.004 * x.abs() / COLLAR_HALF,
            y,
            flat - 0.0045 - 0.024 * t.powf(1.3) - out,
        )
    }

    /// The part of that collar from (`a`, `b`) to (`c`, `d`).
    #[allow(clippy::too_many_arguments)]
    fn collar_piece(
        &self,
        a: f32,
        b: f32,
        c: f32,
        d: f32,
        out: f32,
        color: V3,
        thick: bool,
    ) -> Mesh {
        let mut m = Mesh::default();
        let n = 24u32;
        let w = n + 1;
        for layer in 0..if thick { 2 } else { 1 } {
            let (off, tone) = if layer == 0 {
                (out, color)
            } else {
                (out - 0.0022, color * 0.62)
            };
            for j in 0..=n {
                for i in 0..=n {
                    m.points.push(self.collar_point(
                        mix(a, c, i as f32 / n as f32),
                        mix(b, d, j as f32 / n as f32),
                        off,
                    ));
                    m.colors.push(tone);
                    m.uvs.push(Vec2::ZERO);
                }
            }
        }
        let under = w * w;
        for j in 0..n {
            for i in 0..n {
                let k = j * w + i;
                m.tris
                    .extend_from_slice(&[k, k + 1, k + w, k + 1, k + w + 1, k + w]);
                if thick {
                    m.tris.extend(
                        [k, k + w, k + 1, k + 1, k + w, k + w + 1]
                            .into_iter()
                            .map(|v| v + under),
                    );
                }
            }
        }
        if thick {
            let rim: Vec<u32> = (0..n)
                .chain((0..n).map(|k| k * w + n))
                .chain((0..n).map(|k| n * w + n - k))
                .chain((0..n).map(|k| (n - k) * w))
                .collect();
            for q in 0..rim.len() {
                let e = rim[q];
                let f = rim[(q + 1) % rim.len()];
                m.tris
                    .extend_from_slice(&[e, e + under, f, f, e + under, f + under]);
            }
        }
        m
    }

    /// The back of a sailor collar as its own piece of cloth: it folds over the shoulders and stands away from her back lower down.
    fn standing_collar(&mut self, fill: V3, stripe: V3) {
        let (high, low, half) = (COLLAR_HIGH, COLLAR_LOW, COLLAR_HALF);
        let plain = MaterialKind::Plain;
        let back = self.collar_piece(-half, high, half, low, 0.0, fill, true);
        self.sew_plain(back);
        for (inset, w) in [(0.007f32, 0.0036f32), (0.015, 0.0036)] {
            let across = self.collar_piece(
                -half + inset,
                low + inset + w,
                half - inset,
                low + inset,
                0.0012,
                stripe,
                false,
            );
            self.attach(across, self.chest, plain, None);
            for s in [-1.0f32, 1.0] {
                let a = s * (half - inset);
                let b = s * (half - inset - w);
                let outer = inset < 0.01;
                let top = if outer { 0.706 } else { 0.7125 };
                let down =
                    self.collar_piece(a.min(b), top, a.max(b), low + inset, 0.0012, stripe, false);
                self.attach(down, self.chest, plain, None);
                // On over the shoulder to meet the stripe in front.
                let front = self.fit_sheet(if outer { (94.0, 716.0) } else { (85.5, 720.0) });
                let ridge = self.collar_point(s * (half - inset - w / 2.0), top, 0.0012);
                let meet = self.on(s * front.0, front.1, 0.0066, true);
                let over = (ridge + meet) / 2.0 + Vec3::new(s * 0.0035, 0.0068, 0.0);
                self.attach(
                    strand(
                        &[ridge + Vec3::new(0.0, -0.002, 0.0), over, meet],
                        &[(0.0019, 0.0007), (0.0019, 0.0007)],
                        stripe,
                        None,
                        16,
                        10,
                        false,
                        |_| Vec3::new(s * 0.7, 0.7, 0.0),
                    ),
                    self.chest,
                    plain,
                    None,
                );
            }
        }
        // Over each shoulder, joining it to the front.
        for s in [-1.0f32, 1.0] {
            self.attach(
                strand(
                    &[
                        Vec3::new(s * 0.034, 0.7375, 0.0),
                        Vec3::new(s * 0.060, 0.7265, 0.0),
                        Vec3::new(s * 0.086, 0.7065, 0.0),
                    ],
                    &[(0.013, 0.0035), (0.016, 0.0040), (0.013, 0.0035)],
                    fill,
                    None,
                    16,
                    20,
                    false,
                    |_| Vec3::new(s * 0.4, 1.0, 0.0),
                ),
                self.chest,
                plain,
                None,
            );
        }
    }

    /// Cuffs and patches. `at` follows the middle of the upper sleeve from 0 to 1.
    pub(crate) fn finish_sleeve(
        &mut self,
        s: f32,
        wrist: V3,
        upper_node: usize,
        fore_node: usize,
        at: impl Fn(f32) -> V3,
    ) {
        let (plain, line) = (MaterialKind::Plain, MaterialKind::Line);
        // A sewn-on square of cloth on the outside of the arm.
        let mend = |body: &mut Self, t: f32, out: f32, color: V3| {
            let a = at(t - 0.075);
            let b = at(t + 0.075);
            let turn = 0.35f32;
            let away = Vec3::new(s * turn.cos(), 0.0, turn.sin());
            for (w, thick, grow, c) in [
                (0.0165f32, 0.0010f32, 0.10f32, ink_color()),
                (0.0148, 0.0018, 0.0, color),
            ] {
                let p = a + (a - b) * grow + away * out;
                let q = b + (b - a) * grow + away * out;
                body.attach(
                    strand(
                        &[p, (p + q) / 2.0, q],
                        &[(w, thick), (w, thick)],
                        c,
                        None,
                        6,
                        12,
                        false,
                        |_| away,
                    ),
                    upper_node,
                    plain,
                    None,
                );
            }
            let side = Vec3::new(-turn.sin() * s, 0.0, turn.cos()) * 0.0150;
            for i in 0..4 {
                let p = a + (b - a) * (i as f32 + 0.5) / 4.0 + away * (out + 0.002);
                for e in [-1.0f32, 1.0] {
                    let stitch = [0.8f32, 1.0, 1.25].map(|k| p + side * e * k + away * 0.0012);
                    body.crease(&stitch, 0.0009, ink_color(), upper_node, None, |_| away);
                }
            }
        };
        match self.style.top {
            Top::Blazer => {
                // The jacket sleeve ends above the hoodie's cuff.
                self.attach(
                    stack(
                        &[
                            (0.486, 0.0235, 0.026, 0.026),
                            (0.488, 0.0272, 0.0300, 0.0300),
                            (0.505, 0.0282, 0.0310, 0.0310),
                            (0.520, 0.0270, 0.0300, 0.0300),
                        ],
                        wrist.x,
                        wrist.z - 0.001,
                        self.tint.top,
                        5,
                        28,
                    ),
                    fore_node,
                    plain,
                    Some(line),
                );
                for y in [0.496f32, 0.507] {
                    self.attach(
                        ball(
                            Vec3::new(wrist.x + s * 0.0225, y, wrist.z - 0.021),
                            Vec3::splat(0.0036),
                            gold_tone(),
                        ),
                        fore_node,
                        plain,
                        Some(MaterialKind::Fine),
                    );
                }
            }
            Top::Cardigan | Top::Vest | Top::Sweater | Top::Hoodie | Top::Bomber | Top::Track => {
                let cuff = self.tint.cuff;
                self.attach(
                    stack(
                        &[
                            (0.453, 0.0185, 0.021, 0.021),
                            (0.455, 0.0232, 0.026, 0.026),
                            (0.487, 0.0245, 0.0272, 0.0272),
                            (0.490, 0.019, 0.021, 0.021),
                        ],
                        wrist.x,
                        wrist.z,
                        cuff,
                        5,
                        28,
                    ),
                    fore_node,
                    plain,
                    Some(line),
                );
                let ring = |y: f32, a: f32, out: f32| {
                    Vec3::new(
                        wrist.x + a.cos() * (0.0222 + out),
                        y,
                        wrist.z + a.sin() * (0.0250 + out),
                    )
                };
                for i in 0..14 {
                    let a = i as f32 / 14.0 * TAU;
                    self.crease(
                        &[
                            ring(0.457, a, 0.0014),
                            ring(0.470, a, 0.0022),
                            ring(0.484, a, 0.0026),
                        ],
                        0.0007,
                        cuff * 0.62,
                        fore_node,
                        None,
                        |p| Vec3::new(p.x - wrist.x, 0.0, p.z - wrist.z),
                    );
                }
                if self.style.top == Top::Cardigan {
                    let tone = if s < 0.0 {
                        rgb(172.0, 146.0, 128.0)
                    } else {
                        rgb(158.0, 148.0, 138.0)
                    };
                    mend(self, 0.60, 0.0365, tone);
                }
            }
            Top::Scarf => {
                if s > 0.0 {
                    mend(self, 0.42, 0.0335, rgb(146.0, 130.0, 122.0));
                }
            }
            Top::Jersey
            | Top::Duffle
            | Top::Trench
            | Top::Pinafore
            | Top::Slipped
            | Top::Officer
            | Top::Caped
            | Top::Longcoat => {
                // A plain turned cuff.
                let tone = if self.style.top == Top::Pinafore {
                    self.tint.top * 0.94
                } else {
                    self.tint.cuff
                };
                self.attach(
                    stack(
                        &[
                            (0.455, 0.0195, 0.022, 0.022),
                            (0.457, 0.0252, 0.0282, 0.0282),
                            (0.492, 0.0262, 0.0292, 0.0292),
                            (0.494, 0.021, 0.023, 0.023),
                        ],
                        wrist.x,
                        wrist.z,
                        tone,
                        5,
                        28,
                    ),
                    fore_node,
                    plain,
                    Some(line),
                );
            }
            Top::Sailor | Top::Tee | Top::Shirt => {}
        }
    }

    /// Socks, bandage and plaster on a bare leg. The last two go on the thigh of the same side as `s`.
    pub(crate) fn dress_leg(&mut self, s: f32, x: f32, shin: usize) {
        let thigh = self.thigh[if s < 0.0 { 0 } else { 1 }];
        let (plain, line) = (MaterialKind::Plain, MaterialKind::Line);
        let sock = self.tint.sock;
        if self.style.legs == Legwear::Short {
            let m = self.shaded(
                stack(
                    &[
                        (0.062, 0.0178, 0.0212, 0.0212),
                        (0.10, 0.0184, 0.0224, 0.0224),
                        (0.150, 0.0230, 0.0258, 0.0322),
                        (0.160, 0.0238, 0.0264, 0.0330),
                        (0.1625, 0.0205, 0.023, 0.029),
                    ],
                    x,
                    -0.005,
                    sock,
                    5,
                    36,
                ),
                |p| 1.06 - 0.18 * smooth(0.006, 0.024, (p.x - x).abs()),
            );
            self.attach(m, shin, plain, Some(line));
        } else {
            // Loose socks, slumped into folds.
            let rows: [(f32, f32, f32, f32); 10] = [
                (0.060, 0.0215, 0.0250, 0.0250),
                (0.071, 0.0255, 0.0290, 0.0290),
                (0.081, 0.0225, 0.0265, 0.0265),
                (0.094, 0.0262, 0.0298, 0.0300),
                (0.106, 0.0232, 0.0270, 0.0280),
                (0.120, 0.0262, 0.0295, 0.0320),
                (0.134, 0.0245, 0.0280, 0.0325),
                (0.150, 0.0252, 0.0285, 0.0342),
                (0.163, 0.0262, 0.0292, 0.0350),
                (0.1655, 0.0215, 0.024, 0.030),
            ];
            let m = self.shaded(stack(&rows, x, -0.005, sock, 6, 36), |p| {
                1.04 - 0.12 * smooth(0.008, 0.026, (p.x - x).abs())
            });
            self.attach(m, shin, plain, Some(line));
            let skin = |y: f32, dx: f32| {
                let mut i = 0;
                while i < rows.len() - 2 && y > rows[i + 1].0 {
                    i += 1;
                }
                let f = (y - rows[i].0) / (rows[i + 1].0 - rows[i].0);
                let w = mix(rows[i].1, rows[i + 1].1, f);
                let d = mix(rows[i].2, rows[i + 1].2, f);
                Vec3::new(
                    x + dx,
                    y,
                    -0.005 + d * (1.0 - (dx / w) * (dx / w)).max(0.0).sqrt() + 0.0010,
                )
            };
            for dx in [-0.016f32, -0.008, 0.0, 0.008, 0.016] {
                self.crease(
                    &[skin(0.162, dx), skin(0.155, dx), skin(0.148, dx)],
                    0.0007,
                    sock * 0.6,
                    shin,
                    None,
                    |_| Vec3::Z,
                );
            }
            for (y, d) in [(0.121f32, 1.0f32), (0.096, -1.0), (0.076, 1.0)] {
                self.crease(
                    &[
                        skin(y + 0.006 * d, -0.014),
                        skin(y - 0.003, -0.002),
                        skin(y + 0.002, 0.012),
                    ],
                    0.0011,
                    sock * 0.62,
                    shin,
                    None,
                    |_| Vec3::Z,
                );
            }
        }
        if self.style.bandage && self.style.bottom == Bottom::Skirt && s < 0.0 {
            // Bandage above the knee.
            self.attach(
                stack(
                    &[
                        (0.262, 0.0265, 0.0310, 0.0310),
                        (0.264, 0.0285, 0.0335, 0.0335),
                        (0.296, 0.0300, 0.0358, 0.0358),
                        (0.298, 0.0275, 0.0330, 0.0330),
                    ],
                    x,
                    -0.002,
                    rgb(224.0, 217.0, 208.0),
                    5,
                    36,
                ),
                thigh,
                plain,
                Some(line),
            );
            for (y0, y1) in [(0.286f32, 0.290f32), (0.280, 0.274), (0.268, 0.273)] {
                let edge = [-0.020f32, -0.010, 0.0, 0.010, 0.020].map(|dx| {
                    let u = dx / 0.0295;
                    Vec3::new(
                        x + dx,
                        mix(y0, y1, dx / 0.04 + 0.5),
                        -0.002 + 0.0352 * (1.0 - u * u).max(0.0).sqrt(),
                    )
                });
                self.crease(&edge, 0.0008, ink_color(), thigh, None, |_| Vec3::Z);
            }
        }
        if self.style.plaster && s < 0.0 {
            for k in 0..3 {
                let d = k as f32 * 0.005;
                self.crease(
                    &[
                        Vec3::new(x - 0.008 + d, 0.238, 0.0285),
                        Vec3::new(x - 0.005 + d, 0.232, 0.0290),
                        Vec3::new(x - 0.003 + d, 0.226, 0.0285),
                    ],
                    0.0008,
                    rgb(150.0, 84.0, 78.0),
                    thigh,
                    None,
                    |_| Vec3::Z,
                );
            }
        }
    }
}

/// Top, bottom and half-width of the standing sailor collar.
const COLLAR_HIGH: f32 = 0.737;
const COLLAR_LOW: f32 = 0.613;
const COLLAR_HALF: f32 = 0.085;
