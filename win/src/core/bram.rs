use std::f32::consts::{PI, TAU};
use std::ops::{Deref, DerefMut};

use glam::{Quat, Vec2, Vec3, Vec4};

use crate::core::creature::{
    BEAT, CreatureBase, INK, Moment, WHITE, euler, joined, turned, world_point,
};
use crate::core::face::Expression;
use crate::core::habits::{Habit, during};
use crate::core::mesh::{Mesh, V3, rgb, smooth, strand};
use crate::core::pose::Mode;
use crate::core::style::Style;

/// The top of his tree stump.
pub const STUMP: f32 = 0.125;
/// The underside of his body, standing.
pub const UNDER: f32 = 0.066;
/// How far he comes down to sit on the floor.
pub const LOW: f32 = 0.062;

const SHOULDER: V3 = Vec3::new(0.150, 0.455, 0.010);
const PAW: V3 = Vec3::new(0.220, 0.290, 0.036);
const MOUTH: V3 = Vec3::new(0.045, 0.528, 0.232);
const TUMMY: V3 = Vec3::new(0.075, 0.330, 0.186);
const UP: V3 = Vec3::new(0.262, 0.655, 0.035);
const CHEST: V3 = Vec3::new(0.092, 0.392, 0.204);

/// A place on the right of the screen, on the side of paw `i`.
fn mirrored(i: usize, p: V3) -> V3 {
    if i == 0 { Vec3::new(-p.x, p.y, p.z) } else { p }
}

/// Bram, a bear cub the forest has grown over: moss on his head and back, twigs for antlers, two mushrooms. An original design, and it should stay one.
/// His arms have no elbows. Every pose says where his paws go, and the arms reach there.
pub struct Bram {
    pub base: CreatureBase,
    paws: [V3; 2],
    /// Turn, roll, lift and how squashed he is.
    place: Vec4,
}

impl Deref for Bram {
    type Target = CreatureBase;
    fn deref(&self) -> &CreatureBase {
        &self.base
    }
}

impl DerefMut for Bram {
    fn deref_mut(&mut self) -> &mut CreatureBase {
        &mut self.base
    }
}

/// Where he would like everything to be.
struct Shape {
    yaw: f32,
    roll: f32,
    lift: f32,
    squash: f32,
    // Bent forward, turned, tilted.
    hips: V3,
    belly: V3,
    head: V3,
    // Swung, spread and lifted.
    leg: Vec2,
    out: Vec2,
    step: Vec2,
    paw: [V3; 2],
    ears: f32,
    tail: f32,
}

impl Default for Shape {
    fn default() -> Self {
        Self {
            yaw: 0.0,
            roll: 0.0,
            lift: 0.0,
            squash: 0.0,
            hips: Vec3::ZERO,
            belly: Vec3::ZERO,
            head: Vec3::ZERO,
            leg: Vec2::ZERO,
            out: Vec2::ZERO,
            step: Vec2::ZERO,
            paw: [mirrored(0, PAW), PAW],
            ears: 0.0,
            tail: 0.0,
        }
    }
}

impl Shape {
    /// A place for a paw as if it were the one on the right of the screen.
    fn put(&mut self, i: usize, p: V3) {
        self.paw[i] = mirrored(i, p);
    }
    fn both(&mut self, p: V3) {
        self.put(0, p);
        self.put(1, p);
    }
    /// The whole arm swung forward from the shoulder.
    fn swing(&mut self, i: usize, a: f32) {
        self.put(i, SHOULDER + Quat::from_rotation_x(-a) * (PAW - SHOULDER));
    }
    fn ease(&mut self, i: usize, p: V3, k: f32) {
        let to = mirrored(i, p);
        self.paw[i] += (to - self.paw[i]) * k;
    }
    fn ease_both(&mut self, p: V3, k: f32) {
        self.ease(0, p, k);
        self.ease(1, p, k);
    }
}

fn egg(c: V3, r: V3, colour: V3) -> Mesh {
    CreatureBase::egg(c, r, colour, 2.0, 0.0)
}

impl Bram {
    pub fn new(style: Style) -> Self {
        let mut b = Self {
            base: CreatureBase::new(style),
            paws: [mirrored(0, PAW), PAW],
            place: Vec4::ZERO,
        };
        b.build();
        let size = b.size();
        b.base.finish_build(size);
        let face = b.base.face;
        b.show(face);
        b
    }

    pub fn size(&self) -> f32 {
        0.93 * self.base.style.height.scale()
    }
    /// The middle of the head, standing.
    pub fn brow(&self) -> f32 {
        0.63 * self.size()
    }
    pub fn crown(&self) -> f32 {
        0.95 * self.size()
    }
    pub fn hang(&self) -> f32 {
        UNDER * self.size()
    }
    pub fn headroom(&self) -> f32 {
        0.94 * self.size()
    }
    /// Half his width, for clicks.
    pub fn girth(&self) -> f32 {
        0.21 * self.size()
    }
    /// Pace in body heights a second, steps a second (in radians) and how far each leg swings.
    pub fn gait(&self) -> (f32, f32, f32) {
        (0.21, 7.0, 0.45)
    }
    /// How far the head comes down when he sits. Less than nothing on the stump, which lifts him.
    pub fn sunk(&self, seat: f32, raised: bool) -> f32 {
        (if raised { UNDER - STUMP } else { LOW }) * seat * self.size()
    }
    /// The middle of his paws when he hangs, for the edge they hold.
    pub fn holds_at(&self, _pull: f32) -> f32 {
        let y = |n: &str| self.graph.world_position(self.joints[n]).y;
        (y("pawL") + y("pawR")) / 2.0 - 0.012 * self.size()
    }
    /// Where he holds a clock up, in the world.
    pub fn clock_at(&self) -> V3 {
        let p = (self.paws[0] + self.paws[1]) / 2.0 + Vec3::new(0.0, 0.022, 0.050);
        world_point(&self.graph, self.joints["belly"], p - self.rest["belly"])
    }
    pub fn held_visible(&self, name: &str) -> bool {
        self.held
            .get(name)
            .is_some_and(|h| !self.graph.nodes[h.node].hidden)
    }
    /// How many things he has in his paws, leaving out the stump and the drops of water.
    pub fn holding(&self) -> usize {
        ["book", "honey", "acorn", "can"]
            .iter()
            .filter(|n| self.held_visible(n))
            .count()
    }

    /// Another height or nature on the same build. Anything else needs a new Bram.
    pub fn restyle(&mut self, s: Style) {
        if s.build_key() != self.base.style.build_key() {
            return;
        }
        self.base.style = s;
        let (root, size) = (self.base.root, self.size());
        self.graph.nodes[root].scale = Vec3::splat(size);
    }

    pub fn show(&mut self, e: Expression) {
        self.base.face = e;
        self.express(&e);
    }

    pub fn act(&mut self, m: &Moment, e: &mut Expression) {
        self.pose(m, e);
        self.base.step_spring(m.dt, m.speed);
    }

    fn hide(&mut self, joint: &str, hidden: bool) {
        let j = self.joints[joint];
        self.graph.nodes[j].hidden = hidden;
    }
    fn stretch(&mut self, joint: &str, scale: V3) {
        let j = self.joints[joint];
        self.graph.nodes[j].scale = scale;
    }
    fn angle(&mut self, joint: &str, v: V3) {
        let j = self.joints[joint];
        self.graph.nodes[j].orientation = euler(v);
    }
    fn hold(&mut self, item: &str, position: V3, angles: V3) {
        let n = self.held[item].node;
        self.graph.nodes[n].position = position;
        self.graph.nodes[n].orientation = euler(angles);
    }

    // MARK: Model

    fn build(&mut self) {
        let v = Vec3::new;
        let (ink, white) = (INK, WHITE);
        let style = self.base.style.clone();
        let b = &mut self.base;
        let fur = style.top_colour.tone().unwrap_or(rgb(150.0, 104.0, 72.0));
        let moss = style.skirt_colour.tone().unwrap_or(rgb(124.0, 146.0, 78.0));
        let deep = fur * v(0.75, 0.73, 0.78);
        let leafy = moss * v(0.79, 0.92, 0.95);
        let pale = rgb(234.0, 208.0, 172.0);
        let wood = rgb(108.0, 82.0, 62.0);
        let red = rgb(192.0, 82.0, 66.0);

        b.joint("hips", v(0.0, 0.20, 0.0), None);
        b.joint("belly", v(0.0, 0.34, 0.0), Some("hips"));
        b.joint("head", v(0.0, 0.50, 0.01), Some("belly"));
        b.add(
            egg(v(0.0, 0.245, 0.0), v(0.200, 0.180, 0.180), fur),
            "hips",
            true,
        );
        b.add(
            egg(v(0.0, 0.375, 0.0), v(0.180, 0.190, 0.165), fur),
            "belly",
            true,
        );
        b.add(
            CreatureBase::egg(v(0.0, 0.625, 0.020), v(0.196, 0.165, 0.172), fur, 2.15, 0.0),
            "head",
            true,
        );
        b.add(
            egg(v(0.0, 0.568, 0.172), v(0.078, 0.056, 0.050), pale),
            "head",
            true,
        );
        b.joint("nose", v(0.0, 0.594, 0.220), Some("head"));
        b.add(
            egg(v(0.0, 0.594, 0.220), v(0.024, 0.016, 0.013), ink),
            "nose",
            false,
        );

        // Moss over the crown and down the back, with a scalloped edge.
        fn mossy(b: &mut CreatureBase, moss: V3, c: V3, r: V3, from: f32, n: &str, back: bool) {
            const COUNT: usize = 15;
            for i in 0..COUNT {
                let a = i as f32 / COUNT as f32 * TAU;
                let u = ((i * 5) % 4) as f32 / 4.0;
                let e = from + 0.10 * u;
                if back && a.cos() > 0.2 {
                    continue;
                }
                let way = Vec3::new(a.sin() * e.cos(), e.sin(), a.cos() * e.cos());
                b.add(
                    egg(
                        c + way * r,
                        Vec3::new(0.044, 0.030, 0.044) * (0.9 + 0.3 * u),
                        if i % 3 == 0 { moss * 0.92 } else { moss },
                    ),
                    n,
                    true,
                );
            }
        }
        b.add(
            CreatureBase::egg(
                v(0.0, 0.668, 0.008),
                v(0.188, 0.138, 0.168),
                moss,
                2.15,
                0.0,
            ),
            "head",
            true,
        );
        mossy(
            b,
            moss,
            v(0.0, 0.625, 0.020),
            v(0.186, 0.158, 0.160),
            0.52,
            "head",
            false,
        );
        b.add(
            egg(v(0.0, 0.400, -0.050), v(0.166, 0.150, 0.132), moss),
            "belly",
            true,
        );
        mossy(
            b,
            moss,
            v(0.0, 0.375, -0.02),
            v(0.176, 0.180, 0.158),
            -0.12,
            "belly",
            true,
        );

        // His mouth: shut, and open.
        b.joint("lips", v(0.0, 0.562, 0.224), Some("head"));
        b.joint("mouth", v(0.0, 0.556, 0.217), Some("head"));
        b.add(
            CreatureBase::fine(&[v(0.0, 0.578, 0.226), v(0.0, 0.562, 0.225)], 0.0045, ink),
            "head",
            false,
        );
        b.add(
            egg(
                v(0.0, 0.548, 0.212),
                v(0.021, 0.019, 0.012),
                rgb(98.0, 42.0, 44.0),
            ),
            "mouth",
            false,
        );
        b.add(
            egg(
                v(0.0, 0.540, 0.219),
                v(0.012, 0.008, 0.007),
                rgb(212.0, 112.0, 108.0),
            ),
            "mouth",
            false,
        );

        for s in [-1.0f32, 1.0] {
            let q = if s < 0.0 { "L" } else { "R" };
            let named = |part: &str| format!("{part}{q}");
            let side = v(s, 1.0, 1.0);
            let eye = v(s * 0.082, 0.634, 0.176);
            let (open, shut, glad) = (named("eye"), named("shut"), named("glad"));
            for n in [&open, &shut, &glad] {
                b.joint(n, eye, Some("head"));
            }
            b.add(egg(eye, v(0.0175, 0.0215, 0.012), ink), &open, false);
            b.add(
                egg(
                    eye + v(-0.005, 0.009, 0.011),
                    v(0.0055, 0.007, 0.004),
                    white,
                ),
                &open,
                false,
            );
            let lid = |way: f32| {
                CreatureBase::fine(
                    &[
                        v(s * 0.052, 0.633, 0.187),
                        v(s * 0.080, 0.633 + way, 0.181),
                        v(s * 0.108, 0.633, 0.166),
                    ],
                    0.0068,
                    ink,
                )
            };
            b.add(lid(-0.013), &shut, false);
            b.add(lid(0.018), &glad, false);
            b.add(
                CreatureBase::fine(
                    &[
                        v(0.0, 0.562, 0.225),
                        v(s * 0.014, 0.553, 0.223),
                        v(s * 0.028, 0.560, 0.218),
                    ],
                    0.0045,
                    ink,
                ),
                "lips",
                false,
            );
            b.add(
                egg(
                    v(s * 0.128, 0.588, 0.146),
                    v(0.026, 0.015, 0.012),
                    rgb(222.0, 140.0, 112.0),
                ),
                "head",
                false,
            );
            let ear = named("ear");
            b.joint(&ear, v(s * 0.150, 0.715, 0.01), Some("head"));
            b.add(
                egg(v(s * 0.166, 0.735, 0.010), v(0.050, 0.050, 0.030), fur),
                &ear,
                true,
            );
            b.add(
                egg(v(s * 0.166, 0.733, 0.032), v(0.029, 0.029, 0.014), pale),
                &ear,
                false,
            );

            // Twig antlers with a leaf or two.
            let twig = named("twig");
            b.joint(&twig, v(s * 0.070, 0.785, 0.01), Some("head"));
            b.add(
                CreatureBase::tube(
                    &[
                        v(s * 0.066, 0.770, 0.01),
                        v(s * 0.086, 0.840, 0.008),
                        v(s * 0.112, 0.905, 0.0),
                    ],
                    &[0.013, 0.011, 0.007],
                    wood,
                    None,
                ),
                &twig,
                true,
            );
            b.add(
                CreatureBase::tube(
                    &[
                        v(s * 0.086, 0.838, 0.008),
                        v(s * 0.062, 0.868, 0.012),
                        v(s * 0.052, 0.900, 0.012),
                    ],
                    &[0.008, 0.007, 0.005],
                    wood,
                    None,
                ),
                &twig,
                true,
            );
            let leaves: Vec<(V3, V3)> = if s < 0.0 {
                vec![
                    (
                        Vec3::new(-0.112, 0.900, 0.0),
                        Vec3::new(-0.170, 0.935, 0.006),
                    ),
                    (
                        Vec3::new(-0.052, 0.898, 0.012),
                        Vec3::new(-0.030, 0.946, 0.014),
                    ),
                ]
            } else {
                vec![(Vec3::new(0.112, 0.900, 0.0), Vec3::new(0.158, 0.948, 0.006))]
            };
            for (at, tip) in leaves {
                b.add(
                    strand(
                        &[at, (at + tip) / 2.0 + v(0.0, 0.006, 0.0), tip],
                        &[(0.004, 0.003), (0.019, 0.004), (0.002, 0.002)],
                        leafy,
                        None,
                        24,
                        16,
                        false,
                        |_| Vec3::new(0.1, 0.2, 1.0),
                    ),
                    &twig,
                    true,
                );
            }

            // An arm stretches along itself, which is not along any axis of its joint. So "arm" and "paw" turn their Y along the arm
            // and stretch there, and what hangs on them is turned back by "sleeve" and "pad" (see `reach`).
            let (arm, sleeve, paw, pad) =
                (named("arm"), named("sleeve"), named("paw"), named("pad"));
            b.joint(&arm, SHOULDER * side, Some("belly"));
            b.joint(&sleeve, SHOULDER * side, Some(&arm));
            b.joint(&paw, PAW * side, Some(&sleeve));
            b.joint(&pad, PAW * side, Some(&paw));
            b.add(
                CreatureBase::tube(
                    &[
                        v(s * 0.138, 0.470, 0.008),
                        v(s * 0.188, 0.400, 0.018),
                        v(s * 0.214, 0.325, 0.030),
                    ],
                    &[0.050, 0.058, 0.056],
                    fur,
                    None,
                ),
                &sleeve,
                true,
            );
            b.add(egg(PAW * side, v(0.058, 0.060, 0.056), deep), &pad, true);

            let leg = named("leg");
            b.joint(&leg, v(s * 0.095, 0.130, 0.01), Some("hips"));
            b.add(
                CreatureBase::tube(
                    &[
                        v(s * 0.095, 0.150, 0.005),
                        v(s * 0.100, 0.090, 0.008),
                        v(s * 0.100, 0.045, 0.012),
                    ],
                    &[0.075, 0.074, 0.070],
                    fur,
                    None,
                ),
                &leg,
                true,
            );
            b.add(
                CreatureBase::egg(
                    v(s * 0.102, 0.042, 0.040),
                    v(0.074, 0.046, 0.092),
                    deep,
                    2.0,
                    0.10,
                ),
                &leg,
                true,
            );
        }
        b.joint("tail", v(0.0, 0.200, -0.170), Some("hips"));
        b.add(
            egg(v(0.0, 0.205, -0.195), v(0.048, 0.046, 0.044), moss),
            "tail",
            true,
        );

        // Two mushrooms between his antlers.
        b.joint("caps", v(0.0, 0.785, 0.035), Some("head"));
        for (x, y, z, r) in [
            (-0.008f32, 0.795f32, 0.030f32, 0.034f32),
            (0.030, 0.795, 0.052, 0.022),
        ] {
            b.add(
                CreatureBase::tube(
                    &[v(x, y - 0.01, z), v(x + 0.004, y + r * 1.1, z)],
                    &[r * 0.36, r * 0.30],
                    pale,
                    None,
                ),
                "caps",
                true,
            );
            b.add(
                CreatureBase::egg(
                    v(x + 0.005, y + r * 1.25, z),
                    v(r, r * 0.66, r),
                    red,
                    2.0,
                    0.75,
                ),
                "caps",
                true,
            );
            for a in [0.2f32, 1.5, -1.0] {
                b.add(
                    egg(
                        v(
                            x + 0.005 + a.sin() * r * 0.62,
                            y + r * 1.62,
                            z + a.cos() * r * 0.62,
                        ),
                        Vec3::splat(r * 0.17),
                        white,
                    ),
                    "caps",
                    false,
                );
            }
        }
        if style.scarf {
            let wool = style.extra_colour.dot();
            b.add(
                CreatureBase::egg(v(0.0, 0.484, 0.008), v(0.166, 0.036, 0.156), wool, 2.4, 0.0),
                "belly",
                true,
            );
            b.add(
                strand(
                    &[
                        v(0.062, 0.480, 0.150),
                        v(0.078, 0.420, 0.176),
                        v(0.082, 0.345, 0.186),
                    ],
                    &[(0.024, 0.016), (0.030, 0.014), (0.032, 0.012)],
                    wool,
                    Some(wool * 0.88),
                    20,
                    18,
                    false,
                    |_| Vec3::new(0.2, 0.1, 1.0),
                ),
                "belly",
                true,
            );
        }
        Self::build_things(b, wood, leafy);
    }

    /// What he holds, and his seat.
    fn build_things(b: &mut CreatureBase, wood: V3, leafy: V3) {
        let v = Vec3::new;
        let bark = rgb(126.0, 94.0, 70.0);
        let cut = rgb(222.0, 188.0, 142.0);
        let mut m = turned(
            &[
                (0.0, 0.196, bark),
                (0.012, 0.186, bark),
                (0.03, 0.176, bark),
                (0.10, 0.172, bark),
                (0.118, 0.174, bark),
                (0.1185, 0.172, cut * 0.92),
                (0.1245, 0.160, cut),
                (0.125, 0.158, cut),
            ],
            36,
        );
        for p in m.points.iter_mut().filter(|p| p.y < 0.118) {
            let a = p.x.atan2(p.z);
            let d = 1.0 + 0.035 * (a * 7.0).sin() + 0.02 * (a * 13.0 + 1.0).sin();
            p.x *= d;
            p.z *= d;
        }
        let mut m = joined(&m);
        for a in [0.75f32, -1.1, 2.4] {
            m.add(&egg(
                v(a.sin() * 0.172, 0.110, a.cos() * 0.172),
                v(0.040, 0.026, 0.026),
                leafy,
            ));
        }
        b.item("stump", &m, None, true);

        // A big book, open toward him: two covers, and pages between them.
        let mut m = Mesh::default();
        for s in [-1.0f32, 1.0] {
            let turn = Quat::from_rotation_y(s * -0.32);
            let mut leaf = Mesh::default();
            leaf.add_box(
                v(s * 0.066, 0.0, 0.0),
                v(0.066, 0.084, 0.0055),
                rgb(86.0, 108.0, 126.0),
                0.0,
            );
            leaf.add_box(
                v(s * 0.062, 0.0, -0.010),
                v(0.060, 0.077, 0.0055),
                rgb(244.0, 236.0, 218.0),
                0.0,
            );
            // A fresh mesh works its normals out again after the turn.
            let mut one = Mesh::default();
            one.points = leaf.points.iter().map(|&p| turn * p).collect();
            one.colors = leaf.colors;
            one.uvs = leaf.uvs;
            one.tris = leaf.tris;
            m.add(&one);
        }
        m.add(&strand(
            &[
                v(0.052, 0.034, 0.028),
                v(0.066, 0.004, 0.033),
                v(0.074, -0.028, 0.036),
            ],
            &[(0.003, 0.002), (0.020, 0.003), (0.002, 0.002)],
            rgb(214.0, 178.0, 104.0),
            None,
            18,
            12,
            false,
            |_| Vec3::new(0.3, 0.0, 1.0),
        ));
        b.item("book", &m, Some("belly"), true);

        // A pot of honey.
        let clay = rgb(198.0, 128.0, 84.0);
        let honey = rgb(236.0, 172.0, 62.0);
        let mut m = joined(&turned(
            &[
                (-0.052, 0.036, clay),
                (-0.048, 0.046, clay),
                (-0.010, 0.058, clay),
                (0.026, 0.050, clay),
                (0.034, 0.044, clay),
                (0.038, 0.050, clay),
                (0.050, 0.050, clay),
                (0.052, 0.045, clay * 0.8),
                (0.046, 0.041, honey),
                (0.050, 0.010, honey),
            ],
            36,
        ));
        m.add(&egg(v(0.030, 0.020, 0.040), v(0.012, 0.028, 0.010), honey));
        m.add(&egg(v(-0.002, 0.034, 0.049), v(0.011, 0.016, 0.008), honey));
        b.item("honey", &m, Some("belly"), true);

        // An acorn, a little watering can, and the drops from it.
        let nut = rgb(196.0, 142.0, 84.0);
        let m = turned(
            &[
                (-0.030, 0.0012, rgb(176.0, 124.0, 70.0)),
                (-0.026, 0.006, nut),
                (-0.012, 0.018, nut),
                (0.006, 0.0205, nut),
                (0.008, 0.0250, wood),
                (0.018, 0.0235, wood),
                (0.026, 0.014, wood),
                (0.028, 0.004, wood),
                (0.040, 0.003, wood),
                (0.041, 0.001, wood),
            ],
            36,
        );
        b.item("acorn", &m, Some("belly"), true);

        let tin = rgb(112.0, 154.0, 160.0);
        let mut m = joined(&turned(
            &[
                (-0.036, 0.034, tin),
                (-0.034, 0.038, tin),
                (0.028, 0.034, tin),
                (0.034, 0.030, tin),
                (0.034, 0.024, tin * 0.7),
            ],
            36,
        ));
        m.add(&CreatureBase::tube(
            &[
                v(-0.030, -0.018, 0.0),
                v(-0.062, 0.006, 0.0),
                v(-0.088, 0.036, 0.0),
            ],
            &[0.009, 0.008, 0.007],
            tin,
            None,
        ));
        m.add(&egg(
            v(-0.093, 0.041, 0.0),
            v(0.017, 0.012, 0.015),
            tin * 0.9,
        ));
        m.add(&CreatureBase::tube(
            &[
                v(0.030, 0.024, 0.0),
                v(0.062, 0.022, 0.0),
                v(0.060, -0.016, 0.0),
                v(0.034, -0.024, 0.0),
            ],
            &[0.006, 0.006, 0.006, 0.006],
            tin * 0.9,
            None,
        ));
        for p in &mut m.points {
            *p *= 1.35;
        }
        b.item("can", &m, Some("head"), true);
        let drop = egg(
            Vec3::ZERO,
            v(0.0080, 0.0120, 0.0080),
            rgb(132.0, 190.0, 214.0),
        );
        for i in 0..4 {
            b.item(&format!("drop{i}"), &drop, Some("head"), true);
        }
    }

    // MARK: Face

    pub fn express(&mut self, e: &Expression) {
        let shut = e.lid > 0.9 && !e.happy;
        for q in ["L", "R"] {
            let eye = format!("eye{q}");
            self.hide(&format!("glad{q}"), !e.happy);
            self.hide(&format!("shut{q}"), !shut);
            self.hide(&eye, e.happy || shut);
            self.stretch(
                &eye,
                Vec3::new(
                    1.0 + 0.16 * e.wide,
                    (1.0 + 0.20 * e.wide) * (1.0 - 0.62 * e.lid),
                    1.0,
                ),
            );
            self.shift(
                &eye,
                Vec3::new(e.gaze[0] * 0.0075, e.gaze[1] * 0.0065, 0.0),
                1.0,
            );
        }
        let open = e.mouth.min(1.7);
        self.hide("mouth", open < 0.05);
        self.stretch(
            "mouth",
            Vec3::new(0.75 + 0.35 * open, 0.45 + 0.75 * open, 1.0),
        );
        self.hide("lips", open > 0.45);
        self.stretch(
            "lips",
            Vec3::new(1.0 + 0.18 * e.smile, 1.0 + 0.45 * e.smile, 1.0),
        );
    }

    // MARK: Pose

    pub fn pose(&mut self, m: &Moment, e: &mut Expression) {
        let v = Vec3::new;
        let on_off = |on: bool, much: f32| if on { much } else { 0.0 };
        let mut t = Shape::default();
        let mut k = 1.0 - (-9.0 * m.dt).exp();
        let quick = |rate: f32| 1.0 - (-rate * m.dt).exp();
        let (c, time, sit) = (m.clock, m.time, m.seat);
        let breath = (c * if m.mode == Mode::Sleep { 1.4 } else { 2.1 }).sin();
        let during = |a: f32, b: f32, soft: f32| during(time, a, b, soft);

        t.squash = breath * 0.007;
        t.both(PAW + v(0.002 + 0.003 * breath, 0.0, 0.004));
        t.roll = (c * 0.8).sin() * 0.010;
        t.head.z = (c * 0.7).sin() * 0.025;
        if matches!(
            m.mode,
            Mode::Idle
                | Mode::Wave
                | Mode::Sit
                | Mode::Chair
                | Mode::Ledge
                | Mode::Think
                | Mode::Hips
                | Mode::Behind
                | Mode::Own
                | Mode::Habit
                | Mode::Yawn
        ) {
            // Head first, then the rest of him.
            let turn = m.look.x.atan2(0.9);
            t.yaw = (turn * 0.42).clamp(-0.5, 0.5);
            t.head.y = (turn * 0.45).clamp(-0.5, 0.5);
            t.head.x = (-m.look.y * 0.32).clamp(-0.28, 0.20);
            let near = |x: f32| ((x * 1.4).clamp(-1.0, 1.0) * 4.0).round() / 4.0;
            e.gaze = [near(m.look.x), near(m.look.y)];
        }
        if sit > 0.0 && !matches!(m.mode, Mode::Held | Mode::Fall) {
            t.yaw = t.yaw * 0.4 + m.side * 0.38 * sit;
            t.head.y -= m.side * 0.22 * sit;
            if !matches!(m.mode, Mode::Walk | Mode::Ledge) {
                t.ease_both(TUMMY + v(0.055, -0.010, 0.004 + 0.004 * breath), sit);
            }
        }
        match m.mode {
            Mode::Walk => {
                // A waddle: his weight rolls onto the foot that is down.
                let (s, o) = m.stride.sin_cos();
                t.yaw = m.heading * 1.12;
                t.leg = Vec2::new(-s, s) * self.gait().2;
                t.step = Vec2::new(o.max(0.0), (-o).max(0.0)) * 0.026;
                t.roll = -o * 0.085;
                t.head = v(0.03, 0.0, o * 0.055);
                t.belly = v(0.05, s * 0.10, 0.0);
                t.lift = 0.010 * o.abs();
                t.swing(0, s * 0.55);
                t.swing(1, -s * 0.55);
                t.ears = o.abs() * 0.12;
                k = quick(18.0);
            }
            Mode::Held => {
                let s = (c * 7.0).sin();
                t.both(v(0.285, 0.505 + 0.012 * (c * 5.0).sin(), 0.050));
                t.leg = Vec2::new(-0.25 + s * 0.30, -0.25 - s * 0.30);
                t.out = Vec2::splat(0.14);
                t.head.x = 0.12;
                t.ears = -0.25;
            }
            Mode::Fall => {
                t.both(v(0.292, 0.570, 0.030));
                t.leg = Vec2::new(-0.45, -0.20);
                t.out = Vec2::splat(0.20);
                t.ears = -0.35;
                k = quick(15.0);
            }
            Mode::Wave => {
                t.put(0, v(0.300 + 0.038 * (c * 10.0).sin(), 0.610, 0.055));
                t.belly.z = 0.05;
                t.head.z = 0.11;
                e.smile = 0.8;
                t.tail = 1.0;
            }
            Mode::Stretch => {
                let up = during(0.0, 2.2, 0.7);
                t.ease_both(UP, up);
                t.belly.x = -0.10 * up;
                t.head.x = -0.16 * up;
                t.squash = -0.055 * up;
                t.roll = (time * 3.0).sin() * 0.05 * up;
                e.lid = on_off(up > 0.5, 1.0);
                e.mouth = on_off(up > 0.5, 0.6);
            }
            Mode::Spin => {
                t.both(v(0.310, 0.440, 0.030));
                t.ears = -0.3;
                e.smile = 1.0;
            }
            Mode::Sulk => {
                t.yaw = PI * 0.94;
                t.head.x = 0.20;
                t.belly.x = 0.05;
                t.both(PAW + v(-0.015, -0.005, 0.02));
                t.ears = 0.45;
            }
            Mode::Sleep => {
                t.belly.x = 0.12 + breath * 0.015;
                t.head = v(0.26 + breath * 0.03, 0.0, 0.17);
                t.squash = breath * 0.014;
                t.ears = 0.35;
                e.lid = 1.0;
                t.both(TUMMY + v(0.010, 0.006, 0.004 + 0.005 * breath));
                t.yaw = m.side * 0.38;
            }
            Mode::Chair => {
                // Up on his stump, feet swinging.
                let s = (c * 2.6).sin() * smooth(0.9, 1.0, sit);
                t.leg = Vec2::new(s, -s) * 0.16;
                t.head.z += (c * 1.3).sin() * 0.04;
            }
            Mode::Leap => {
                t.yaw = PI;
                t.both(if time > 0.25 {
                    v(0.225, 0.700, 0.030)
                } else {
                    v(0.24, 0.32, -0.02)
                });
                t.leg = if time > 0.35 {
                    Vec2::new(-0.4, 0.1)
                } else {
                    Vec2::ZERO
                };
                k = quick(16.0);
            }
            Mode::Hang => {
                // Seen from behind, his paws over the edge and his feet kicking.
                let a = m.pull.min(1.0);
                let b = (m.pull - 1.0).max(0.0);
                let s = (c * 4.0).sin() * (1.0 - b);
                t.yaw = PI;
                t.both(
                    v(0.225, 0.700, 0.030)
                        .lerp(v(0.250, 0.500, 0.060), a)
                        .lerp(v(0.225, 0.270, 0.060), b),
                );
                t.leg = Vec2::splat(-0.1 - 0.4 * a * (1.0 - b)) + Vec2::new(s, -s) * 0.28;
                t.head.x = 0.10 * a;
                t.roll = s * 0.03;
                t.tail = 0.6;
                k = quick(14.0);
            }
            Mode::Ledge => {
                let on = smooth(0.9, 1.0, sit);
                let s = (c * 2.8).sin();
                t.yaw = m.side * 0.55;
                t.leg = Vec2::new(s, -s) * 0.26 * on;
                t.both(v(0.232, 0.262, 0.050));
                t.roll = s * 0.014;
                t.head.z += (c * 1.4).sin() * 0.07;
                e.smile = 0.5;
            }
            Mode::Bow => {
                let down = during(0.1, 1.6, 0.7);
                t.hips.x = 0.16 * down;
                t.belly.x = 0.28 * down;
                t.head.x = 0.02 * down;
                t.ease_both(TUMMY, down);
                e.lid = on_off(down > 0.5, 1.0);
            }
            Mode::Think => {
                t.put(0, v(0.062, 0.488, 0.222));
                t.put(1, TUMMY);
                t.head = v(-0.05, 0.10, 0.12 + (c * 0.9).sin() * 0.02);
                e.gaze = [0.5, 0.75];
            }
            Mode::Hips => {
                t.both(v(0.206, 0.262, 0.085));
                t.belly.x = -0.07;
                e.smile = 0.6;
            }
            Mode::Behind => {
                t.both(v(0.150, 0.300, -0.160));
                t.belly.x = 0.08;
                t.head.z = 0.10 * (c * 0.8).sin();
                e.smile = 0.5;
            }
            Mode::Own => {
                // A hug: arms wide, rocking on his feet, and then wrapped round you, or as near as he can get.
                let wide = during(0.1, 2.0, 0.5);
                let shut = during(2.1, 4.3, 0.45);
                t.ease_both(v(0.322, 0.500 + 0.014 * (time * 9.0).sin(), 0.105), wide);
                t.ease_both(v(0.052, 0.400, 0.212), shut);
                t.roll = (time * 6.0).sin() * 0.05 * wide + (time * 2.6).sin() * 0.05 * shut;
                t.lift = (time * 6.0).sin().abs() * 0.014 * wide;
                t.head.x = 0.14 * shut - 0.05 * wide;
                t.head.z = 0.14 * shut;
                t.squash = 0.03 * shut;
                t.tail = 1.0;
                e.smile = 1.0;
                e.happy = shut > 0.5;
                e.mouth = on_off(wide > 0.5, 0.5);
                k = quick(13.0);
            }
            Mode::Yawn => {
                let up = during(0.15, 2.3, 0.7);
                let open = during(0.55, 2.0, 0.5);
                t.ease(1, v(0.085, 0.505, 0.236), up);
                t.head = v(
                    -0.20 * open + 0.12 * smooth(2.4, 3.0, time),
                    t.head.y * 0.4,
                    0.07 * up,
                );
                t.belly.x = -0.06 * open;
                t.squash = -0.03 * open;
                t.ears = 0.3 * open;
                e.mouth = (open * 1.7 * 5.0).round() / 5.0;
                e.lid = on_off(up > 0.35, 1.0);
            }
            Mode::Dance => {
                // Stamps from foot to foot, then paws in the air, then a spin and a bow.
                let b = time * BEAT;
                let sway = (b * PI).sin();
                let on = smooth(0.0, 1.0, b) * (1.0 - smooth(18.0, 18.6, b));
                let raise = smooth(7.6, 8.6, b) * (1.0 - smooth(15.4, 16.2, b));
                let done = smooth(18.0, 18.6, b);
                t.roll = sway * 0.12 * on;
                t.step = Vec2::new((-sway).max(0.0), sway.max(0.0)) * 0.050 * on;
                t.lift = sway.abs() * 0.016 * on;
                t.squash = (0.5 - sway.abs()) * 0.05 * on;
                t.belly = v(0.30 * done, sway * 0.16 * on, -sway * 0.05 * on);
                t.head = v(0.12 * done + 0.05 * sway.abs() * on, 0.0, -sway * 0.12 * on);
                for i in 0..2 {
                    let s = if i == 0 { sway } else { -sway };
                    t.ease(i, v(0.205, 0.365 + 0.055 * s, 0.135), on * (1.0 - raise));
                    t.ease(i, UP + v(0.025 - 0.045 * s, 0.012 * s, 0.0), raise);
                }
                if b > 16.0 && b < 18.0 {
                    t.both(v(0.310, 0.440, 0.030));
                }
                t.tail = 1.0;
                e.smile = 0.8;
                e.mouth = on_off(raise > 0.5, 0.4);
                e.happy = done > 0.5;
                k = quick(15.0);
            }
            Mode::Habit => self.fidget(m, &mut t, e),
            Mode::Idle | Mode::Sit | Mode::Routine => {}
        }
        if m.listening && matches!(m.mode, Mode::Idle | Mode::Sit | Mode::Chair) {
            t.head.x += 0.05 * (c * TAU * 1.5).sin();
            t.roll += (c * PI * 1.5).sin() * 0.02;
        }
        if m.happy {
            t.head.z = (c * 5.0).sin() * 0.13;
            t.head.x = 0.08;
            t.tail = 1.0;
            t.ears = 0.15;
            e.happy = true;
            e.smile = 1.0;
        }

        // Seated: down on the floor with his legs out in front, or lifted by the stump that grows under him.
        let grow = if m.raised {
            smooth(0.0, 0.55, sit)
        } else {
            0.0
        };
        let fold = if m.raised {
            smooth(0.45, 1.0, sit)
        } else {
            sit
        };
        let aloft = m.mode == Mode::Ledge;
        let swung = if aloft || m.mode == Mode::Chair {
            1.0
        } else {
            1.0 - fold
        };
        let legs =
            Vec2::splat(-1.38 * fold) + t.leg * swung + Vec2::splat(on_off(aloft, 0.42 * fold));
        let hop = on_off(m.raised, (PI * grow).sin() * 0.03);
        let floor_lift = if aloft {
            0.0
        } else if m.raised {
            STUMP * grow - UNDER * fold + hop
        } else {
            -LOW * fold
        };
        self.turn("hips", t.hips, k);
        self.turn("belly", t.belly + v(m.crouch * 0.10, 0.0, 0.0), k);
        self.turn("head", t.head, k * 0.8);
        let trail = self.trailing();
        for (i, q) in ["L", "R"].into_iter().enumerate() {
            let s = if i == 0 { -1.0f32 } else { 1.0 };
            let leg = format!("leg{q}");
            let kl = (k * 1.5).min(1.0);
            self.turn(
                &leg,
                v(legs[i], s * 0.28 * fold, s * t.out[i] * (1.0 - fold)),
                kl,
            );
            self.shift(&leg, v(0.0, t.step[i] - 0.005 * fold, 0.050 * fold), kl);
            // Ears fold back and twigs whip a little after his head. `ears` droops them; less than nothing pricks them up.
            self.angle(
                &format!("ear{q}"),
                v(
                    trail.z * 0.9 + trail.y * 0.5,
                    0.0,
                    s * (-t.ears * 0.9 - trail.y * 0.7) - trail.x * 0.9,
                ),
            );
            self.angle(
                &format!("twig{q}"),
                v(trail.z * 0.30, 0.0, -trail.x * 0.30 + s * trail.y * 0.12),
            );
        }
        self.angle("caps", v(trail.z * 0.5, 0.0, -trail.x * 0.5));
        self.turn("tail", v(0.0, (c * 15.0).sin() * 0.55 * t.tail, 0.0), 0.5);
        for i in 0..2 {
            let now = self.paws[i];
            let p = now + (t.paw[i] - now) * (k * 1.1).min(1.0);
            self.paws[i] = p;
            self.reach(i, p);
        }

        let goal = Vec4::new(t.yaw, t.roll, t.lift, t.squash);
        let was = self.place;
        let place = was + (goal - was) * Vec4::new(k * 0.65, k, k, k);
        self.place = place;
        let squash = place.w + m.crouch * 0.15;
        // Carried, he swings from the scruff of his neck.
        let from = v(0.0, 0.66, 0.0);
        let swinging = Quat::from_rotation_z(m.swing);
        let turned = Quat::from_rotation_z(place.y) * Quat::from_rotation_y(place.x + m.spin);
        let whole = self.base.whole;
        let n = &mut self.base.graph.nodes[whole];
        n.scale = v(1.0 + squash * 0.55, 1.0 - squash, 1.0 + squash * 0.55);
        n.orientation = swinging * turned;
        n.position = from - swinging * from + v(0.0, place.z + floor_lift, 0.0);

        let stump = self.held["stump"].node;
        let n = &mut self.base.graph.nodes[stump];
        n.hidden = grow <= 0.0 || matches!(m.mode, Mode::Held | Mode::Fall);
        n.scale = v(0.55 + 0.45 * grow, grow.max(0.01), 0.55 + 0.45 * grow);
        n.orientation = Quat::from_rotation_y(m.side * 0.38);
        self.things(m);
    }

    /// Turn the arm so its paw lands on a spot, longer or shorter as needed. He is soft enough for it.
    fn reach(&mut self, i: usize, p: V3) {
        let from = mirrored(i, SHOULDER);
        let a = mirrored(i, PAW) - from;
        let b = p - from;
        let by = (b.length().max(0.05) / a.length()).clamp(0.8, 1.6);
        let way = a.normalize();
        // Longer along the arm only, so it does not get fatter; the paw keeps its size.
        let along = Quat::from_rotation_arc(Vec3::NEG_Y, way);
        let aim = Quat::from_rotation_arc(way, b.normalize_or(way));
        let q = if i == 0 { "L" } else { "R" };
        for (part, turn, long) in [
            ("arm", aim * along, by),
            ("sleeve", along.inverse(), 1.0),
            ("paw", along, 1.0 / by),
            ("pad", along.inverse(), 1.0),
        ] {
            let j = self.joints[&format!("{part}{q}")];
            let n = &mut self.base.graph.nodes[j];
            n.orientation = turn;
            n.scale = Vec3::new(1.0, long, 1.0);
        }
    }

    // MARK: Little habits

    fn fidget(&mut self, m: &Moment, t: &mut Shape, e: &mut Expression) {
        let v = Vec3::new;
        let on_off = |on: bool, much: f32| if on { much } else { 0.0 };
        let (c, time) = (m.clock, m.time);
        let during = |a: f32, b: f32, soft: f32| during(time, a, b, soft);
        if !matches!(m.habit, Habit::Tilt | Habit::Clock) {
            t.head = Vec3::ZERO;
            e.gaze = [0.0, 0.0];
            if m.seat == 0.0 {
                t.yaw *= 0.4;
            }
        }
        match m.habit {
            Habit::Sigh => {
                let full = during(0.1, 1.1, 0.5);
                let out = smooth(1.2, 1.9, time) * (1.0 - smooth(3.3, 4.1, time));
                t.squash = -0.035 * full + 0.05 * out;
                t.head.x = -0.08 * full + 0.22 * out;
                t.belly.x = 0.06 * out;
                t.ears = 0.4 * out;
                e.mouth = on_off(out > 0.3 && time < 2.7, 0.35);
                e.lid = on_off(out > 0.3 && time < 3.0, 1.0);
            }
            Habit::Tilt => {
                let on = during(0.0, 3.9, 0.35);
                t.head.z = 0.32 * on;
                t.roll = 0.03 * on;
                t.ears = -0.2 * on;
            }
            Habit::Stare => {
                let start = time > 7.6 && time < 8.3;
                t.head.x = 0.02;
                t.yaw = 0.0;
                e.gaze = [0.0, 0.25];
                e.mouth = on_off(time > 2.5 && time < 7.6, 0.1);
                e.wide = on_off(start, 1.0);
                t.ears = if start { -0.4 } else { 0.1 };
            }
            Habit::Shiver => {
                // As a wet dog does: once, then again to be sure.
                let on = during(0.7, 2.2, 0.25) + during(3.4, 4.6, 0.25);
                let s = (c * 27.0).sin();
                t.belly = v(0.12, s * 0.20, 0.0) * on;
                t.head = v(0.10, -s * 0.34, s * 0.10) * on;
                t.both(PAW.lerp(v(0.262, 0.330, 0.060), on));
                t.out = Vec2::splat(0.12 * on);
                t.ears = s * 0.6 * on;
                e.lid = on_off(on > 0.4, 1.0);
            }
            Habit::Scratch => {
                let on = during(0.1, 5.8, 0.5);
                let s = (c * 21.0).sin() * during(0.7, 5.4, 0.3);
                t.ease(0, v(0.224 + s * 0.012, 0.640 + s * 0.020, 0.015), on);
                t.head = v(0.06, 0.05, 0.20 + s * 0.012) * on;
                t.belly.z = 0.06 * on;
                t.step[1] = s.max(0.0) * 0.020;
                t.tail = 0.5;
                e.happy = on > 0.6;
                e.smile = 0.8;
            }
            Habit::Sniff => {
                let on = during(0.1, 5.0, 0.5);
                let way = (time * 1.5).sin();
                t.head = v(-0.20 + 0.02 * (c * 16.0).sin(), way * 0.42, 0.0) * on;
                t.belly.x = 0.07 * on;
                t.ears = -0.25 * on;
                e.lid = on_off(on > 0.5 && time < 4.0, 1.0);
                e.wide = on_off(time > 4.2 && time < 5.0, 1.0);
                self.stretch(
                    "nose",
                    Vec3::splat(1.0 + 0.12 * (c * 16.0).sin().max(0.0) * on),
                );
            }
            Habit::Water => {
                let on = during(0.1, 6.2, 0.6);
                t.ease(
                    1,
                    v(0.300, 0.672 + 0.024 * during(1.0, 4.8, 0.6), 0.115),
                    on,
                );
                t.head = v(0.05, 0.0, 0.05) * on;
                t.belly.z = -0.03 * on;
                e.gaze = [0.5, 1.0];
                e.smile = 0.6;
                e.happy = time > 5.0;
            }
            Habit::Acorn => {
                let near = during(3.2, 5.0, 0.5);
                t.both(
                    v(0.066, 0.392, 0.222).lerp(v(0.062, 0.480, 0.246), near)
                        + v(0.0, 0.004 * (c * 3.0).sin(), 0.0),
                );
                t.head.x = 0.16 - 0.05 * near;
                e.gaze = [0.0, if near > 0.5 { -0.5 } else { -1.0 }];
                e.smile = 0.7;
                e.lid = on_off(near > 0.6, 1.0);
                e.happy = time > 5.8;
            }
            Habit::Clock => {
                t.both(CHEST + v(0.012, -0.030, 0.004));
                t.head.z = 0.09;
                e.smile = 0.6;
            }
            Habit::Study => {
                // Follows the lines, and turns a page now and then.
                let page = c % 9.0;
                let turn = smooth(7.6, 8.0, page) * (1.0 - smooth(8.4, 8.9, page));
                let line = (c * 0.45) % 1.0;
                t.both(v(0.118, 0.372, 0.196));
                t.ease(1, v(0.02, 0.440, 0.232), turn);
                t.head = v(0.17, (line - 0.5) * 0.10, 0.02);
                let along = if line < 0.33 {
                    -0.5
                } else if line < 0.66 {
                    0.0
                } else {
                    0.5
                };
                e.gaze = [along, -1.0];
            }
            Habit::Popcorn => {
                // The honey pot under one arm, a pawful every few seconds.
                let bite = time % 4.0;
                let up = smooth(1.0, 1.6, bite) * (1.0 - smooth(2.4, 2.9, bite));
                let dip = smooth(0.2, 0.7, bite) * (1.0 - up);
                t.put(0, v(0.108, 0.300, 0.196));
                t.put(
                    1,
                    v(0.150, 0.345, 0.190)
                        .lerp(v(0.012, 0.392, 0.214), dip)
                        .lerp(MOUTH, up),
                );
                t.head = v(-0.03 + 0.14 * up, 0.12 * m.side, 0.05 * (c * 0.6).sin());
                e.gaze = [0.25, 0.5];
                e.mouth = on_off(bite > 1.5 && bite < 2.1, 0.5);
                e.happy = bite > 2.1 && bite < 3.4;
                e.smile = 0.8;
            }
            Habit::Listen => {
                // Drums along on his belly.
                let on = during(0.1, 10.8, 0.6);
                let beat = c * PI * 3.0;
                let a = beat.sin().max(0.0);
                let b = (-beat.sin()).max(0.0);
                let sway = (beat / 2.0).sin();
                t.put(0, TUMMY + v(0.014, 0.012 + 0.030 * a, 0.012 + 0.055 * a));
                t.put(1, TUMMY + v(0.014, 0.012 + 0.030 * b, 0.012 + 0.055 * b));
                t.roll = sway * 0.05 * on;
                t.head = v(0.04, 0.0, sway * 0.12) * on;
                t.squash = 0.012 * (a + b);
                t.tail = 0.5;
                e.lid = on_off(on > 0.6 && time < 9.0, 1.0);
                e.smile = 1.0;
            }
            _ => {}
        }
    }

    /// Everything he holds is placed after his paws are.
    fn things(&mut self, m: &Moment) {
        let v = Vec3::new;
        let doing = (m.mode == Mode::Habit).then_some(m.habit);
        let c = m.clock;
        let (belly, head) = (self.rest["belly"], self.rest["head"]);
        for (n, h) in [
            ("book", Habit::Study),
            ("honey", Habit::Popcorn),
            ("acorn", Habit::Acorn),
            ("can", Habit::Water),
        ] {
            self.want(n, doing == Some(h), m.dt);
        }
        let paws = self.paws;
        self.hold(
            "book",
            v(0.0, paws[0].y, paws[0].z) + v(0.0, 0.040, 0.052) - belly,
            v(-0.30, 0.0, 0.0),
        );
        self.hold("honey", v(-0.018, 0.330, 0.222) - belly, v(0.05, 0.0, 0.06));
        self.hold(
            "acorn",
            (paws[0] + paws[1]) / 2.0 + v(0.0, 0.030, 0.038) - belly,
            v(0.1, (c * 1.5).sin() * 1.2, 0.18),
        );
        // The can is over his head, so it hangs on it. The paw comes up to meet it.
        let pour = if doing == Some(Habit::Water) {
            smooth(1.0, 1.7, m.time) * (1.0 - smooth(4.8, 5.4, m.time))
        } else {
            0.0
        };
        self.hold(
            "can",
            v(0.258, 0.756 + 0.044 * pour, 0.150) - head,
            v(0.0, 0.30, 0.42 * pour),
        );
        let can = self.held["can"].node;
        let spout = self.graph.nodes[can]
            .local_transform()
            .transform_point3(v(-0.134, 0.050, 0.0));
        for i in 0..4 {
            let f = (c * 1.5 + i as f32 / 4.0) % 1.0;
            let drop = self.held[&format!("drop{i}")].node;
            let n = &mut self.base.graph.nodes[drop];
            n.hidden = pour < 0.9;
            n.position = spout + v(-0.022 * f, -0.008 - 0.012 * f - 0.070 * f * f, 0.0);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::style::{Gender, Look};

    fn play(b: &mut Bram, m: &mut Moment, seconds: f32) -> Expression {
        let mut e = Expression::default();
        for _ in 0..(seconds * 30.0) as usize {
            m.dt = 1.0 / 30.0;
            m.time += m.dt;
            m.clock += m.dt;
            e = Expression::default();
            b.act(m, &mut e);
            b.show(e);
        }
        e
    }

    fn at(b: &Bram, joint: &str) -> V3 {
        b.graph.world_position(b.joints[joint])
    }

    #[test]
    fn meshes_are_whole() {
        let b = Bram::new(Look::Bram.style());
        for d in &b.draw_parts {
            let n = d.mesh.points.len();
            assert!(d.mesh.normals.len() == n && d.mesh.colors.len() == n && d.mesh.ink.len() == n);
            assert!(d.mesh.points.iter().all(|p| p.is_finite()));
        }
        assert_eq!(b.holding(), 0);
        assert!(!b.held_visible("stump"));
    }

    #[test]
    fn paws_land_where_they_are_sent() {
        let mut b = Bram::new(Look::Bram.style());
        for (i, n) in ["pawL", "pawR"].into_iter().enumerate() {
            b.reach(i, mirrored(i, UP));
            // Nothing else has moved, so only the size of him is left.
            let there = mirrored(i, UP) * b.size();
            assert!(
                (at(&b, n) - there).length() < 1e-4,
                "{} {}",
                at(&b, n),
                there
            );
        }
    }

    #[test]
    fn the_stump_lifts_him() {
        let mut b = Bram::new(Look::Bram.style());
        let mut m = Moment {
            mode: Mode::Chair,
            seat: 1.0,
            raised: true,
            ..Moment::default()
        };
        play(&mut b, &mut m, 3.0);
        assert!(b.held_visible("stump"));
        let want = (0.50 + STUMP - UNDER) * b.size();
        assert!((at(&b, "head").y - want).abs() < 0.02);
        assert!(b.sunk(1.0, true) < 0.0 && b.sunk(1.0, false) > 0.0);
    }

    #[test]
    fn holds_only_what_he_needs() {
        let mut b = Bram::new(Look::Bram.style());
        for h in Habit::ALL
            .into_iter()
            .filter(|h| h.suits(Gender::Companion))
        {
            let mut m = Moment {
                mode: Mode::Habit,
                habit: h,
                ..Moment::default()
            };
            play(&mut b, &mut m, 2.4);
            let thing = matches!(
                h,
                Habit::Study | Habit::Popcorn | Habit::Acorn | Habit::Water
            );
            assert_eq!(b.holding(), thing as usize, "{h:?}");
            assert!(
                b.joints
                    .values()
                    .all(|&j| b.graph.world_position(j).length() < 3.0)
            );
        }
    }

    #[test]
    fn hugs_and_yawns() {
        let mut b = Bram::new(Look::Bram.style());
        let mut m = Moment {
            mode: Mode::Own,
            ..Moment::default()
        };
        play(&mut b, &mut m, 1.3);
        assert!(at(&b, "pawL").distance(at(&b, "pawR")) > 0.5);
        play(&mut b, &mut m, 2.1);
        assert!(at(&b, "pawL").distance(at(&b, "pawR")) < 0.2);
        let mut m = Moment {
            mode: Mode::Yawn,
            ..Moment::default()
        };
        assert!(play(&mut b, &mut m, 1.6).mouth > 1.0);
        assert!(!b.graph.nodes[b.joints["mouth"]].hidden);
    }
}
