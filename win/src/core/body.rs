use std::collections::HashMap;

use glam::{Mat4, Quat, Vec2, Vec3, Vec4};

use crate::core::face::{self, Expression};
use crate::core::mesh::{ball, mix, rgb, smooth, stack, strand, Mesh, V3};
use crate::core::skin::{along, part_quat, Helpers, SceneGraph, Stance};
use crate::core::style::Style;

/// Height of the chair cushion in body heights (`Chair.top`).
pub const CHAIR_TOP: f32 = 0.208;
pub const TOP_LIFT: f32 = 0.030;

/// Uniform state shared across skirt/top/hair/tie/hand modifiers.
#[derive(Clone, Debug)]
pub struct ModifierState {
    pub sway_a: Mat4,
    pub sway_b: Mat4,
    pub tie: V3,
    pub legs: V3,
    pub lap: f32,
    pub chair: f32,
    pub leg_a: V3,
    pub leg_b: V3,
    pub into: Mat4,
    pub outof: Mat4,
    pub fingers: [Mat4; 2],
    pub thumb_base: [Vec4; 2],
    pub thumb_tip: [Vec4; 2],
}

impl Default for ModifierState {
    fn default() -> Self {
        Self {
            sway_a: Mat4::ZERO,
            sway_b: Mat4::ZERO,
            tie: Vec3::ZERO,
            legs: Vec3::ZERO,
            lap: 0.0,
            chair: 0.0,
            leg_a: -Vec3::Y,
            leg_b: -Vec3::Y,
            into: Mat4::IDENTITY,
            outof: Mat4::IDENTITY,
            fingers: [Mat4::ZERO; 2],
            thumb_base: [Vec4::new(0.0, 0.0, 0.0, 1.0); 2],
            thumb_tip: [Vec4::new(0.0, 0.0, 0.0, 1.0); 2],
        }
    }
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum TexSlot {
    FrontPage,
    InsidePage,
    BackPage,
    ClockFace,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub enum MaterialKind {
    Plain,
    Line,
    Fine,
    Face,
    Hair,
    HairLine,
    Skirt,
    SkirtLine,
    Top,
    TopLine,
    Inner,
    Ribbon,
    RibbonLine,
    Hand(usize),
    HandLine(usize),
    CreatureLine,
    ChairLine,
    Prop,
    PropLine,
    Textured(TexSlot),
    Shadow,
}

impl MaterialKind {
    pub fn is_outline(self) -> bool {
        matches!(
            self,
            MaterialKind::Line
                | MaterialKind::Fine
                | MaterialKind::HairLine
                | MaterialKind::SkirtLine
                | MaterialKind::TopLine
                | MaterialKind::RibbonLine
                | MaterialKind::HandLine(_)
                | MaterialKind::CreatureLine
                | MaterialKind::ChairLine
                | MaterialKind::PropLine
        )
    }

    pub fn outline_width(self) -> f32 {
        match self {
            MaterialKind::Fine | MaterialKind::HandLine(_) => 0.0013,
            MaterialKind::CreatureLine => 0.0036,
            MaterialKind::ChairLine => 0.0019,
            _ => 0.0021,
        }
    }
}

/// CPU vertex produced by `Body` before GPU upload. Colors are **sRGB** until converted on upload.
#[derive(Clone, Debug)]
pub struct BuiltMesh {
    pub points: Vec<V3>,
    pub normals: Vec<V3>,
    pub colors: Vec<V3>,
    pub uvs: Vec<Vec2>,
    pub ink: Vec<f32>,
    pub tris: Vec<u32>,
    pub joints: Vec<[u32; 4]>,
    pub weights: Vec<[f32; 4]>,
}

impl BuiltMesh {
    /// Converts a CPU `Mesh` into an unskinned `BuiltMesh` shifted by `-origin`.
    pub fn from_mesh(mesh: &Mesh, origin: V3) -> Self {
        let points: Vec<V3> = mesh.points.iter().map(|&p| p - origin).collect();
        let n = points.len();
        let normals = mesh.normals();
        let ink = mesh.ink_values();
        Self {
            points,
            normals,
            colors: mesh.colors.clone(),
            uvs: mesh.uvs.clone(),
            ink,
            tris: mesh.tris.clone(),
            joints: vec![[0; 4]; n],
            weights: vec![[1.0, 0.0, 0.0, 0.0]; n],
        }
    }
}

#[derive(Clone, Debug)]
pub struct DrawPart {
    pub node: usize,
    pub material: MaterialKind,
    pub mesh: BuiltMesh,
    pub skinned: bool,
}

#[derive(Clone, Debug)]
pub struct Tint {
    pub hair: V3,
    pub hair_dark: V3,
    pub light: V3,
    pub cloth: V3,
    pub top: V3,
    pub cuff: V3,
    pub legs: V3,
    pub sock: V3,
    pub shoe: V3,
    pub sole: V3,
    pub skirt: V3,
    pub skirt_dark: V3,
    pub edging: V3,
    pub extra: V3,
}

pub struct Body {
    pub style: Style,
    pub tint: Tint,
    pub graph: SceneGraph,
    pub root: usize,
    pub hips: usize,
    pub lining: usize,
    pub waist: usize,
    pub chest: usize,
    pub neck: usize,
    pub head: usize,
    /// Headphones, shown while there is music.
    pub phones: usize,
    /// The long part of a cape.
    pub fall: usize,
    pub cape: Option<usize>,
    pub collar: [usize; 2],
    pub upper_arm: [usize; 2],
    pub fore_arm: [usize; 2],
    pub hand: [usize; 2],
    pub thigh: [usize; 2],
    pub shin: [usize; 2],
    pub foot: [usize; 2],
    pub toe: [usize; 2],
    pub helpers: Vec<Helpers>,
    pub rest: HashMap<usize, V3>,
    pub hips_at: [V3; 2],
    pub bones: Vec<usize>,
    pub bone_inverse_bind: Vec<Mat4>,
    pub draw_parts: Vec<DrawPart>,
    pub knuckles: [Vec<V3>; 2],
    pub mods: ModifierState,
    pub expression: Expression,
    pub face_rgba: Vec<u8>,
    pub face_dirty: bool,
    pub blouse: Vec<(f32, f32, f32, f32)>,
    pub streak: bool,
    pub texture: (f32, f32),
    pub swings: Option<usize>,
    pub coat: Vec<Mesh>,
    // Pending assembly buffers
    pub(crate) pending: Vec<(usize, MaterialKind, Mesh, bool)>,
    pub(crate) thick: bool,
    pub(crate) skirt_top: bool,
    pub(crate) on_lining: bool,
    pub inner_hidden: bool,
    pub(crate) loose_fn: Option<LooseFn>,
    pub(crate) held_fingers: Option<[Vec4; 12]>,
    pub slim: V3,
    pub stretch: f32,
}

#[derive(Clone, Copy)]
pub(crate) struct LooseFn {
    pub(crate) knot: f32,
    pub(crate) end: f32,
}

impl LooseFn {
    pub(crate) fn eval(self, p: V3) -> f32 {
        let t = ((self.knot - p.y) / (self.knot - self.end)).clamp(0.0, 1.1);
        t * t
    }
}

pub fn skin_color() -> V3 {
    rgb(236.0, 220.0, 208.0)
}
pub fn red_color() -> V3 {
    rgb(134.0, 38.0, 50.0)
}
pub fn ink_color() -> V3 {
    rgb(24.0, 18.0, 22.0)
}
pub fn navy_color() -> V3 {
    rgb(51.0, 52.0, 57.0)
}
pub fn navy_dark() -> V3 {
    rgb(40.0, 40.0, 45.0)
}
pub fn skirt_ref() -> V3 {
    rgb(55.0, 57.0, 63.0)
}
pub fn skirt_dark_ref() -> V3 {
    rgb(34.0, 34.0, 39.0)
}
pub fn piping_color() -> V3 {
    rgb(206.0, 202.0, 190.0)
}
pub fn leather_color() -> V3 {
    rgb(58.0, 54.0, 56.0)
}
pub fn steel_color() -> V3 {
    rgb(150.0, 150.0, 158.0)
}
pub fn jacket_color() -> V3 {
    rgb(44.0, 43.0, 48.0)
}

impl Body {
    pub fn man(&self) -> bool {
        self.style.gender == crate::core::style::Gender::Male
    }

    pub fn trim(&self, y: f32) -> f32 {
        if self.man() {
            1.12 - 0.23 * smooth(0.69, 0.56, y) - 0.03 * smooth(0.55, 0.43, y)
        } else {
            0.89 - 0.13 * smooth(0.69, 0.60, y) + 0.05 * smooth(0.55, 0.43, y)
        }
    }

    pub fn hip_line(&self, y: f32) -> f32 {
        if self.man() {
            1.0
        } else {
            1.0 + 0.13 * smooth(0.590, 0.520, y) * smooth(0.350, 0.475, y)
        }
    }

    pub fn hem(&self) -> f32 {
        self.style
            .top
            .length()
            .unwrap_or(if self.style.top.coat() {
                0.62
            } else if self.man() {
                0.46
            } else {
                0.40
            })
    }

    pub(crate) fn fitted(&self, p: V3) -> V3 {
        if !self.style.top.long_top() {
            let w = 1.0 - 0.045 * smooth(0.67, 0.57, p.y);
            let y = if p.y < 0.66 {
                0.66 - (0.66 - p.y) * 0.80
            } else {
                p.y
            };
            return Vec3::new(p.x * w, y, p.z * w);
        }
        let coat = self.style.top.coat();
        let w = if self.man() {
            1.0 - 0.05 * smooth(0.68, 0.60, p.y)
                - if coat { 0.0 } else { 0.05 * smooth(0.53, 0.42, p.y) }
        } else {
            1.0 - 0.12 * smooth(0.68, 0.615, p.y) + 0.02 * smooth(0.60, 0.46, p.y)
                - if coat { 0.0 } else { 0.085 * smooth(0.53, 0.42, p.y) }
        };
        let hem = self.hem();
        let y = if p.y < 0.545 {
            0.545 - (0.545 - p.y) * hem
        } else {
            p.y
        };
        Vec3::new(p.x * w, y, p.z * w)
    }

    pub fn sleeve(&self) -> f32 {
        if self.man() { 0.89 } else { 0.82 }
    }

    pub(crate) fn is_arm(&self, n: usize) -> bool {
        self.upper_arm.contains(&n) || self.fore_arm.contains(&n) || self.hand.contains(&n)
    }

    pub(crate) fn slim_arm(&self, p: V3) -> V3 {
        let s = if p.x < 0.0 { -1.0 } else { 1.0 };
        let sl = self.sleeve();
        Vec3::new(
            s * (0.084 * if self.man() { 1.13 } else { 0.90 } + (p.x.abs() - 0.084) * sl),
            p.y,
            -0.002 + (p.z + 0.002) * sl,
        )
    }

    pub(crate) fn hand_size(&self, i: usize, p: V3) -> V3 {
        let at = self.rest[&self.hand[i]];
        let sl = self.sleeve();
        at + (p - at) * Vec3::new(0.94 / self.slim.x / sl, 0.96, 0.94 / self.slim.z / sl)
    }

    pub fn drape(&self, p: V3, from: f32, to: f32, depth: f32) -> f32 {
        let a = p.x.atan2(p.z);
        let v = smooth(from, to, p.y);
        1.0 + depth * v * (0.65 * (a * 11.0 + p.y * 16.0).sin() + 0.35 * (a * 23.0 - p.y * 31.0).sin())
            + 0.05 * smooth(0.665, 0.715, p.y)
    }

    pub fn head_size(&self) -> f32 {
        (if self.style.hair == crate::core::style::Hair::Original {
            0.642
        } else {
            0.625
        }) - if self.man() { 0.037 } else { 0.0 }
    }

    pub const GROWN: f32 = 0.984;

    pub fn size(&self) -> f32 {
        Self::GROWN * self.style.height.scale()
    }

    pub fn fabric(&self) -> MaterialKind {
        if self.on_lining {
            MaterialKind::Inner
        } else if self.style.top.long_top() {
            MaterialKind::Top
        } else if self.loose_fn.is_none() {
            MaterialKind::Plain
        } else {
            MaterialKind::Ribbon
        }
    }

    pub fn fabric_line(&self) -> MaterialKind {
        if self.style.top.long_top() {
            MaterialKind::TopLine
        } else if self.loose_fn.is_none() {
            MaterialKind::Line
        } else {
            MaterialKind::RibbonLine
        }
    }

    pub(crate) fn set_joint(&mut self, node: usize, where_: V3, parent: usize) {
        let at = if self.is_arm(node) {
            self.slim_arm(where_)
        } else {
            where_
        } * self.slim;
        let from = self.rest.get(&parent).copied().unwrap_or(Vec3::ZERO);
        self.graph.nodes[node].position = at - from;
        self.graph.nodes[node].parent = Some(parent);
        self.rest.insert(node, at);
    }

    pub fn attach(
        &mut self,
        shape: Mesh,
        node: usize,
        material: MaterialKind,
        edge: Option<MaterialKind>,
    ) {
        let mut mesh = match self.loose_fn {
            Some(lf) => shape.swinging(|p| lf.eval(p)),
            None => shape,
        };
        if self.is_arm(node) {
            for p in &mut mesh.points {
                *p = self.slim_arm(*p);
            }
        }
        if node != self.head {
            let slim = self.slim;
            for p in &mut mesh.points {
                *p *= slim;
            }
        }
        if self.man() {
            let leg_idx = self
                .thigh
                .iter()
                .position(|&x| x == node)
                .or_else(|| self.shin.iter().position(|&x| x == node));
            if let Some(i) = leg_idx {
                let s = if i == 0 { -1.0 } else { 1.0 };
                let x = s * 0.046 * self.slim.x;
                for p in &mut mesh.points {
                    p.x = x + (p.x - x) * 0.86;
                    p.z *= 0.87;
                }
            }
        }
        if node == self.chest || node == self.hips || node == self.lining {
            for p in &mut mesh.points {
                let t = self.trim(p.y);
                p.x *= t;
                p.z *= t;
            }
        }
        if node == self.chest && !self.skirt_top {
            for p in &mut mesh.points {
                *p = self.fitted(*p);
            }
        }
        if let Some(i) = self.hand.iter().position(|&x| x == node) {
            for p in &mut mesh.points {
                *p = self.hand_size(i, *p);
            }
        }
        if node == self.chest && !self.skirt_top {
            let stretch = self.stretch;
            for p in &mut mesh.points {
                if p.y > 0.545 {
                    p.y = 0.545 + (p.y - 0.545) * stretch;
                }
            }
        }
        if node == self.chest || node == self.hips || node == self.lining {
            for p in &mut mesh.points {
                let h = self.hip_line(p.y);
                p.x *= h;
                p.z *= 1.0 + (h - 1.0) * 0.35;
            }
        }
        let mats = match edge {
            Some(e) => vec![material, e],
            None => vec![material],
        };
        let thick = self.thick;
        for m in mats {
            if let Some(idx) = self
                .pending
                .iter()
                .position(|p| p.0 == node && p.1 == m && p.3 == thick)
            {
                self.pending[idx].2.add(&mesh);
            } else {
                let mut joined = Mesh::default();
                joined.add(&mesh);
                self.pending.push((node, m, joined, thick));
            }
        }
    }

    pub fn new(style: Style) -> Self {
        let (hair, dark, light) = style.hair_colour.tones();
        let own = style.top_colour.tone().is_none();
        let cloth = style.top_colour.tone().unwrap_or_else(|| style.top.cloth());
        let vest = style.top == crate::core::style::Top::Vest;
        let skirt = style.skirt_colour.dot();
        let shoe = style.shoe_colour.dot();
        let bare = style.legs != crate::core::style::Legwear::Tights;
        let tint = Tint {
            hair,
            hair_dark: dark,
            light,
            cloth,
            top: if vest { rgb(208.0, 203.0, 194.0) } else { cloth },
            cuff: if own || vest || style.top == crate::core::style::Top::Blazer {
                style.top.cuff()
            } else {
                cloth * 0.82
            },
            legs: if bare {
                skin_color()
            } else {
                style.leg_colour.dot()
            },
            sock: style.leg_colour.dot(),
            shoe,
            sole: if style.shoes == crate::core::style::Shoes::Canvas {
                rgb(216.0, 210.0, 202.0)
            } else {
                shoe * 0.76
            },
            skirt,
            skirt_dark: skirt * (skirt_dark_ref() / skirt_ref()),
            edging: (skirt * (rgb(88.0, 91.0, 101.0) / skirt_ref())).min(Vec3::splat(0.92)),
            extra: style.extra_colour.dot(),
        };
        let blouse = style.top.rows();

        let mut graph = SceneGraph::default();
        let root = graph.add("root", None);
        let hips = graph.add("hips", Some(root));
        let waist = graph.add("waist", Some(hips));
        let lining = graph.add("lining", Some(hips));
        let chest = graph.add("chest", Some(waist));
        let neck = graph.add("neck", Some(chest));
        let head = graph.add("head", Some(neck));
        let phones = graph.add("phones", Some(head));
        graph.nodes[phones].hidden = true;
        let fall = graph.add("fall", Some(chest));
        let collar = [graph.add("collarL", Some(chest)), graph.add("collarR", Some(chest))];
        let upper_arm = [
            graph.add("upperArmL", Some(collar[0])),
            graph.add("upperArmR", Some(collar[1])),
        ];
        let fore_arm = [
            graph.add("foreArmL", Some(upper_arm[0])),
            graph.add("foreArmR", Some(upper_arm[1])),
        ];
        let hand = [
            graph.add("handL", Some(fore_arm[0])),
            graph.add("handR", Some(fore_arm[1])),
        ];
        let thigh = [graph.add("thighL", Some(hips)), graph.add("thighR", Some(hips))];
        let shin = [graph.add("shinL", Some(thigh[0])), graph.add("shinR", Some(thigh[1]))];
        let foot = [graph.add("footL", Some(shin[0])), graph.add("footR", Some(shin[1]))];
        let toe = [graph.add("toeL", Some(foot[0])), graph.add("toeR", Some(foot[1]))];

        let mut b = Self {
            style,
            tint,
            graph,
            root,
            hips,
            lining,
            waist,
            chest,
            neck,
            head,
            phones,
            fall,
            cape: None,
            collar,
            upper_arm,
            fore_arm,
            hand,
            thigh,
            shin,
            foot,
            toe,
            helpers: Vec::new(),
            rest: HashMap::new(),
            hips_at: [Vec3::ZERO; 2],
            bones: Vec::new(),
            bone_inverse_bind: Vec::new(),
            draw_parts: Vec::new(),
            knuckles: [Vec::new(), Vec::new()],
            mods: ModifierState::default(),
            expression: Expression::default(),
            face_rgba: Vec::new(),
            face_dirty: true,
            blouse,
            streak: false,
            texture: (0.0, 0.0),
            swings: None,
            coat: Vec::new(),
            pending: Vec::new(),
            thick: false,
            skirt_top: false,
            on_lining: false,
            inner_hidden: false,
            loose_fn: None,
            held_fingers: None,
            slim: Vec3::new(0.86, 1.0, 0.85),
            stretch: 1.17,
        };

        b.rest.insert(root, Vec3::ZERO);
        b.set_joint(hips, Vec3::new(0.0, 0.5, 0.0), root);
        b.set_joint(waist, Vec3::new(0.0, 0.52, 0.0), hips);
        b.set_joint(lining, Vec3::new(0.0, 0.5, 0.0), hips);
        b.set_joint(chest, Vec3::new(0.0, 0.615, 0.0), waist);
        b.set_joint(neck, Vec3::new(0.0, 0.742, -0.006), chest);
        b.set_joint(head, Vec3::new(0.0, 0.755, 0.0), neck);

        // Pre-place arm/leg joints matching `buildLegs` / `buildArms`
        b.build_legs();
        if b.style.bottom == crate::core::style::Bottom::Skirt {
            b.build_skirt();
        } else {
            b.build_trousers();
        }
        if b.style.top == crate::core::style::Top::Sailor {
            b.build_torso();
        } else {
            b.dress_outfit();
        }
        b.build_arms();
        b.build_head();
        b.build_hair();
        b.build_accessories();
        b.build_cape();
        b.build_phones();

        let size = b.size();
        let head_size = b.head_size();
        b.graph.nodes[root].scale = Vec3::splat(size);
        b.graph.nodes[head].scale = Vec3::new(0.905, 1.0, 0.97) * head_size;
        b.graph.nodes[waist].position.y += 0.010;
        b.graph.nodes[head].position.y += 0.006 + 0.013;
        for i in 0..2 {
            b.graph.nodes[b.collar[i]].position.y += 0.025;
            b.hips_at[i] = b.graph.nodes[b.thigh[i]].position;
            b.graph.nodes[b.foot[i]].scale = Vec3::new(0.86, 1.0, 0.95);
            let s = if i == 0 { -1.0 } else { 1.0 };
            b.graph.nodes[b.foot[i]].position.x -= s * 0.003;
        }

        b.add_helpers();
        b.bind(&[
            MaterialKind::Plain,
            MaterialKind::Line,
            MaterialKind::Fine,
            MaterialKind::Ribbon,
            MaterialKind::RibbonLine,
            MaterialKind::Top,
            MaterialKind::TopLine,
            MaterialKind::Inner,
        ]);
        b.lay_top();
        b.assemble();
        b.set_skirt(Vec3::ZERO, 0.0, 0.0);
        b.set_fingers(&Stance::default().fingers);
        b.face_rgba = face::draw(&b.expression, &b.style);
        b.face_dirty = true;
        b
    }

    fn add_helpers(&mut self) {
        for i in 0..2 {
            let ua_pos = self.graph.nodes[self.upper_arm[i]].position;
            let fa_pos = self.graph.nodes[self.fore_arm[i]].position;
            let sh_pos = self.graph.nodes[self.shin[i]].position;
            let arm_half = self.graph.add("armHalf", Some(self.collar[i]));
            let arm = [
                self.graph.add("arm0", Some(self.collar[i])),
                self.graph.add("arm1", Some(self.collar[i])),
                self.graph.add("arm2", Some(self.collar[i])),
            ];
            for n in [arm_half, arm[0], arm[1], arm[2]] {
                self.graph.nodes[n].position = ua_pos;
            }
            let elbow_half = self.graph.add("elbowHalf", Some(self.upper_arm[i]));
            let fore = [
                self.graph.add("fore0", Some(self.upper_arm[i])),
                self.graph.add("fore1", Some(self.upper_arm[i])),
                self.graph.add("fore2", Some(self.upper_arm[i])),
            ];
            for n in [elbow_half, fore[0], fore[1], fore[2]] {
                self.graph.nodes[n].position = fa_pos;
            }
            let knee_half = self.graph.add("kneeHalf", Some(self.thigh[i]));
            self.graph.nodes[knee_half].position = sh_pos;
            self.helpers.push(Helpers {
                arm_half,
                arm,
                elbow_half,
                fore,
                knee_half,
            });
        }
    }

    fn hold_weights(&self, p: V3, node: usize, thick: bool, at: &impl Fn(usize) -> V3) -> Vec<(usize, f32)> {
        let i = if p.x < 0.0 { 0 } else { 1 };
        let h = self.helpers[i];
        if node == self.upper_arm[i] || node == self.fore_arm[i] {
            let s = at(self.upper_arm[i]).y;
            let e = s - at(self.fore_arm[i]).y;
            let w = s - at(self.hand[i]).y;
            return along(
                &[
                    (self.collar[i], -0.022),
                    (h.arm_half, -0.002),
                    (h.arm[0], 0.020),
                    (h.arm[1], 0.042),
                    (h.arm[2], 0.063),
                    (self.upper_arm[i], e - 0.031),
                    (h.elbow_half, e),
                    (h.fore[0], e + 0.031),
                    (h.fore[1], e + 0.053),
                    (h.fore[2], e + 0.070),
                    (self.fore_arm[i], w - 0.008),
                ],
                s - p.y,
                true,
            );
        }
        if node == self.thigh[i] || node == self.shin[i] {
            let k = at(self.shin[i]).y;
            let a = k - at(self.foot[i]).y;
            return along(
                &[
                    (self.thigh[i], -0.034),
                    (h.knee_half, 0.0),
                    (self.shin[i], 0.034),
                    (self.shin[i], a - 0.022),
                    (self.foot[i], a + 0.012),
                ],
                k - p.y,
                true,
            );
        }
        if node == self.foot[i] {
            return along(
                &[(self.foot[i], -0.014), (self.toe[i], 0.014)],
                p.z - at(self.toe[i]).z,
                false,
            );
        }
        if node != self.chest {
            return vec![(node, 1.0)];
        }
        let mut w = along(
            &[
                (self.hips, at(self.waist).y - 0.020),
                (self.waist, at(self.waist).y + 0.025),
                (self.chest, at(self.chest).y + 0.030),
            ],
            p.y,
            false,
        );
        if thick {
            let c = 0.45 * smooth(0.0, 0.10, p.x.abs());
            return vec![(self.chest, 1.0 - c), (self.collar[i], c)];
        }
        let n = smooth(0.050, 0.030, p.x.abs()) * smooth(at(self.neck).y - 0.006, at(self.neck).y + 0.026, p.y);
        let c = smooth(0.018, 0.050, p.x.abs()) * smooth(0.672, 0.712, p.y);
        let a = 0.5 * smooth(0.044, 0.074, p.x.abs()) * smooth(0.680, 0.722, p.y);
        if n > 0.0 || c > 0.0 {
            w = vec![
                (self.chest, (1.0 - n) * (1.0 - c)),
                (self.neck, n),
                (self.collar[i], (1.0 - n) * c * (1.0 - a)),
                (h.arm_half, (1.0 - n) * c * a),
            ];
            let low = 1.0 - smooth(at(self.chest).y, at(self.chest).y + 0.030, p.y);
            if low > 0.0 {
                w = w.into_iter().map(|(jn, x)| (jn, x * (1.0 - low))).collect();
                w.push((self.waist, low));
                w.sort_by(|a, b| b.1.total_cmp(&a.1));
                w.truncate(4);
            }
        }
        w
    }

    /// Computes transform of node relative to `root` WITHOUT `root`'s own scale/translation/rotation.
    fn placed_in_root(&self, node: usize) -> Mat4 {
        let mut chain = Vec::new();
        let mut cur = node;
        while cur != self.root {
            chain.push(cur);
            cur = self.graph.nodes[cur].parent.expect("child of root");
        }
        let mut m = Mat4::IDENTITY;
        for &idx in chain.iter().rev() {
            m *= self.graph.nodes[idx].local_transform();
        }
        m
    }

    fn bind(&mut self, materials: &[MaterialKind]) {
        let mut bones = vec![self.hips, self.lining, self.waist, self.chest, self.neck, self.head];
        bones.extend(self.collar);
        bones.extend(self.upper_arm);
        bones.extend(self.fore_arm);
        bones.extend(self.thigh);
        bones.extend(self.shin);
        bones.extend(self.foot);
        bones.extend(self.toe);
        for h in &self.helpers {
            bones.push(h.arm_half);
            bones.push(h.elbow_half);
            bones.push(h.knee_half);
            bones.extend(h.arm);
            bones.extend(h.fore);
        }
        let mut number = HashMap::new();
        for (k, &b) in bones.iter().enumerate() {
            number.insert(b, k as u32);
        }
        let mut where_cache = HashMap::new();
        let mut inv_bind = Vec::with_capacity(bones.len());
        for &b in &bones {
            let m = self.placed_in_root(b);
            where_cache.insert(b, m.w_axis.truncate());
            inv_bind.push(m.inverse());
        }
        for &h in &self.hand {
            where_cache.insert(h, self.placed_in_root(h).w_axis.truncate());
        }
        self.bones = bones;
        self.bone_inverse_bind = inv_bind;
        let at = |n: usize| where_cache[&n];

        for &mat in materials {
            let mut whole = Mesh::default();
            let mut joints = Vec::new();
            let mut weights = Vec::new();
            let matching: Vec<_> = self
                .pending
                .iter()
                .filter(|p| {
                    p.1 == mat && Some(p.0) != self.cape && p.0 != self.fall
                })
                .cloned()
                .collect();
            for (node, _, mesh, thick) in matching {
                let start = whole.points.len();
                let from = self.rest[&node];
                let scale = self.graph.nodes[node].scale;
                let to = at(node);
                whole.add(&mesh.moved(from, scale, to));
                for &q in &whole.points[start..] {
                    let mut w: Vec<(usize, f32)> = self
                        .hold_weights(q, node, thick, &at)
                        .into_iter()
                        .filter(|x| x.1 > 0.0005)
                        .collect();
                    let sum: f32 = w.iter().map(|x| x.1).sum();
                    let denom = if sum > 0.0 { sum } else { 1.0 };
                    while w.len() < 4 {
                        w.push((node, 0.0));
                    }
                    let mut j4 = [0u32; 4];
                    let mut w4 = [0.0f32; 4];
                    for k in 0..4 {
                        j4[k] = *number.get(&w[k].0).unwrap_or(&0);
                        w4[k] = w[k].1 / denom;
                    }
                    joints.push(j4);
                    weights.push(w4);
                }
            }
            if whole.points.is_empty() {
                continue;
            }
            let cape = self.cape;
            let fall = self.fall;
            self.pending
                .retain(|p| p.1 != mat || Some(p.0) == cape || p.0 == fall);
            let normals = whole.normals();
            let ink = whole.ink_values();
            self.draw_parts.push(DrawPart {
                node: self.root,
                material: mat,
                skinned: true,
                mesh: BuiltMesh {
                    points: whole.points,
                    normals,
                    colors: whole.colors,
                    uvs: whole.uvs,
                    ink,
                    tris: whole.tris,
                    joints,
                    weights,
                },
            });
        }
    }

    fn assemble(&mut self) {
        let pending = std::mem::take(&mut self.pending);
        for (node, mat, mesh, _) in pending {
            let origin = self.rest.get(&node).copied().unwrap_or(Vec3::ZERO);
            let points: Vec<V3> = mesh.points.iter().map(|&p| p - origin).collect();
            let n = points.len();
            let normals = mesh.normals();
            let ink = mesh.ink_values();
            self.draw_parts.push(DrawPart {
                node,
                material: mat,
                skinned: false,
                mesh: BuiltMesh {
                    points,
                    normals,
                    colors: mesh.colors,
                    uvs: mesh.uvs,
                    ink,
                    tris: mesh.tris,
                    joints: vec![[0; 4]; n],
                    weights: vec![[1.0, 0.0, 0.0, 0.0]; n],
                },
            });
        }
    }

    pub fn lay_top(&mut self) {
        if !self.style.top.long_top() {
            return;
        }
        let mut m = self.graph.nodes[self.hips].local_transform();
        m.w_axis += m.y_axis * TOP_LIFT;
        self.mods.into = m.inverse();
        self.mods.outof = m;
    }

    pub fn hold(&mut self, s: &Stance, grounded: bool) {
        self.graph.nodes[self.root].position = s.place;
        self.graph.nodes[self.root].orientation = s.turn;
        self.graph.nodes[self.hips].orientation = s.hips;
        self.lay_top();
        let groups = [
            self.upper_arm,
            self.fore_arm,
            self.hand,
            self.thigh,
            self.shin,
            self.foot,
        ];
        for (k, group) in groups.iter().enumerate() {
            for i in 0..2 {
                self.graph.nodes[group[i]].orientation = s.limbs[k * 2 + i];
            }
        }
        self.graph.nodes[self.waist].orientation = s.waist;
        self.graph.nodes[self.chest].orientation = s.chest;
        self.graph.nodes[self.neck].orientation = s.neck;
        self.graph.nodes[self.head].orientation = s.head;

        for i in 0..2 {
            let h = self.helpers[i];
            let upper = s.collar[i].inverse() * s.limbs[i];
            let lower = s.limbs[2 + i];
            let untwist = |k: usize, much: f32| {
                let angle = if much == 1.0 {
                    s.twist[k]
                } else {
                    s.wound[k] * much
                };
                Quat::from_axis_angle(Vec3::Y, -angle)
            };
            self.graph.nodes[self.collar[i]].orientation = s.collar[i];
            self.graph.nodes[self.upper_arm[i]].orientation = upper;
            for k in 0..3 {
                let left = 1.0 - (k as f32) / 3.0;
                self.graph.nodes[h.arm[k]].orientation = upper * untwist(i, left);
                self.graph.nodes[h.fore[k]].orientation = lower * untwist(2 + i, left);
            }
            self.graph.nodes[h.arm_half].orientation = part_quat(upper * untwist(i, 1.0), 0.5);
            self.graph.nodes[h.elbow_half].orientation = part_quat(lower * untwist(2 + i, 1.0), 0.5);
            self.graph.nodes[h.knee_half].orientation = part_quat(s.limbs[8 + i], 0.5);

            let w = self.graph.transform_from_root(self.foot[i]);
            let ahead = w.z_axis.truncate().normalize_or_zero();
            let ball_pt = w * self.graph.nodes[self.toe[i]].position.extend(1.0);
            let down = (-ahead.y).clamp(-1.0, 1.0).asin().clamp(0.0, 0.7)
                * if grounded {
                    1.0 - smooth(0.030, 0.065, ball_pt.y)
                } else {
                    0.0
                };
            let prev = self.graph.nodes[self.toe[i]].orientation;
            self.graph.nodes[self.toe[i]].orientation =
                prev.slerp(Quat::from_axis_angle(Vec3::X, -down), 0.3);
        }
    }

    pub fn set_hair(&mut self, v: &[V3; 8]) {
        self.mods.sway_a = Mat4::from_cols(
            v[0].extend(0.0),
            v[1].extend(0.0),
            v[2].extend(0.0),
            v[3].extend(0.0),
        );
        self.mods.sway_b = Mat4::from_cols(
            v[4].extend(0.0),
            v[5].extend(0.0),
            v[6].extend(0.0),
            v[7].extend(0.0),
        );
    }

    pub fn set_tie(&mut self, way: V3) {
        let back = self.graph.nodes[self.waist].orientation * self.graph.nodes[self.chest].orientation;
        let v = if self.style.top.long_top() {
            back.mul_vec3(way * Vec3::new(0.6, 0.6, 0.4))
        } else {
            (self.graph.nodes[self.hips].orientation * back).mul_vec3(way)
        };
        self.mods.tie = v;
    }

    pub fn set_skirt(&mut self, v: V3, lap: f32, chair: f32) {
        self.graph.nodes[self.lining].scale = Vec3::new(1.0, 1.0 - 0.62 * chair, 1.0);
        self.inner_hidden = chair > 0.35;
        self.graph.nodes[self.fall].scale = Vec3::new(
            1.0 - 0.12 * chair,
            1.0 - 0.50 * chair - 0.30 * lap * (1.0 - chair),
            1.0 - 0.42 * chair,
        );
        self.mods.legs = v;
        self.mods.lap = lap;
        self.mods.chair = chair;
        self.mods.leg_a = self.graph.nodes[self.thigh[0]]
            .orientation
            .mul_vec3(-Vec3::Y);
        self.mods.leg_b = self.graph.nodes[self.thigh[1]]
            .orientation
            .mul_vec3(-Vec3::Y);
    }

    pub fn restyle(&mut self, s: Style) {
        if s.build_key() != self.style.build_key() {
            return;
        }
        self.style = s;
        self.graph.nodes[self.root].scale = Vec3::splat(self.size());
        self.face_rgba = face::draw(&self.expression, &self.style);
        self.face_dirty = true;
    }

    pub fn brow(&self) -> f32 {
        0.83 * self.style.height.scale()
    }

    pub fn crown(&self) -> f32 {
        (0.95 + self.style.headwear.tall()) * self.style.height.scale()
    }

    pub fn ledge_hang(&self) -> f32 {
        CHAIR_TOP * self.size()
    }

    pub fn headroom(&self) -> f32 {
        0.70 * self.style.height.scale()
    }

    pub fn holds_at(&self, pull: f32) -> f32 {
        let y0 = self.graph.world_position(self.hand[0]).y;
        let y1 = self.graph.world_position(self.hand[1]).y;
        (y0 + y1) * 0.5 + mix(0.055, -0.020, (pull - 1.0).max(0.0))
    }

    pub fn set_fingers(&mut self, v: &[Vec4; 12]) {
        if self.held_fingers.as_ref() == Some(v) {
            return;
        }
        self.held_fingers = Some(*v);
        for i in 0..2 {
            self.mods.fingers[i] =
                Mat4::from_cols(v[i * 6], v[i * 6 + 1], v[i * 6 + 2], v[i * 6 + 3]);
            self.mods.thumb_base[i] = v[i * 6 + 4];
            self.mods.thumb_tip[i] = v[i * 6 + 5];
        }
    }

    pub fn bone_matrices(&self) -> Vec<Mat4> {
        self.bones
            .iter()
            .zip(&self.bone_inverse_bind)
            .map(|(&b, &inv)| self.placed_in_root(b) * inv)
            .collect()
    }

    pub fn show(&mut self, e: Expression) {
        if e == self.expression {
            return;
        }
        self.expression = e;
        self.face_rgba = face::draw(&e, &self.style);
        self.face_dirty = true;
    }

    // MARK: Part builders

    pub fn shaded(&self, mut mesh: Mesh, amount: impl Fn(V3) -> f32) -> Mesh {
        for i in 0..mesh.points.len() {
            mesh.colors[i] *= amount(mesh.points[i]);
        }
        mesh
    }

    pub fn crease(
        &mut self,
        points: &[V3],
        width: f32,
        color: V3,
        to: usize,
        material: Option<MaterialKind>,
        out: impl Fn(V3) -> V3,
    ) {
        let m = strand(
            points,
            &[
                (0.0003, 0.0003),
                (width * 1.45, 0.0007),
                (width, 0.0007),
                (0.0003, 0.0003),
            ],
            color,
            None,
            16,
            8,
            false,
            out,
        );
        self.attach(m, to, material.unwrap_or(MaterialKind::Plain), None);
    }

    fn build_legs(&mut self) {
        let bare = self.style.legs != crate::core::style::Legwear::Tights
            || self.style.bottom == crate::core::style::Bottom::Trousers;
        for i in 0..2 {
            let s = if i == 0 { -1.0f32 } else { 1.0f32 };
            let x = s * 0.046;
            let a = self.thigh[i];
            let b = self.shin[i];
            let c = self.foot[i];
            let t = self.toe[i];
            self.set_joint(a, Vec3::new(x, 0.375, -0.004), self.hips);
            self.set_joint(b, Vec3::new(x, 0.235, -0.002), a);
            self.set_joint(c, Vec3::new(x, 0.085, -0.01), b);
            self.set_joint(t, Vec3::new(x, 0.014, 0.044), c);

            let form = |p: V3| {
                let side_part = if bare {
                    1.0 - 0.07 * smooth(0.010, 0.027, (p.x - x).abs())
                } else {
                    1.10 - 0.22 * smooth(0.006, 0.027, (p.x - x).abs())
                };
                side_part
                    * (1.0 - 0.16 * smooth(0.338, 0.344, p.y))
                    * (1.0 - if bare { 0.02 } else { 0.10 } * smooth(0.012, 0.0, (p.y - 0.222).abs()))
            };

            if self.style.bottom != crate::core::style::Bottom::Trousers {
                let thigh_m = self.shaded(
                    stack(
                        &[
                            (0.203, 0.012, 0.012, 0.012),
                            (0.213, 0.0215, 0.024, 0.024),
                            (0.235, 0.0258, 0.029, 0.030),
                            (0.29, 0.0275, 0.033, 0.033),
                            (0.40, 0.035, 0.042, 0.042),
                        ],
                        x,
                        -0.002,
                        self.tint.legs,
                        5,
                        36,
                    ),
                    form,
                );
                self.attach(thigh_m, a, MaterialKind::Plain, Some(MaterialKind::Line));
                let shin_m = self.shaded(
                    stack(
                        &[
                            (0.065, 0.0165, 0.020, 0.020),
                            (0.10, 0.0170, 0.021, 0.021),
                            (0.16, 0.0225, 0.025, 0.032),
                            (0.200, 0.0258, 0.028, 0.032),
                            (0.235, 0.0246, 0.028, 0.029),
                            (0.252, 0.017, 0.020, 0.020),
                            (0.262, 0.008, 0.009, 0.009),
                        ],
                        x,
                        -0.005,
                        self.tint.legs,
                        5,
                        36,
                    ),
                    form,
                );
                self.attach(shin_m, b, MaterialKind::Plain, Some(MaterialKind::Line));
                let knee_col = if bare {
                    self.tint.legs * Vec3::new(0.84, 0.70, 0.68)
                } else {
                    self.tint.legs * 0.62
                };
                for (dx, y0, y1) in [(-0.012f32, 0.246f32, 0.226f32), (0.013, 0.243, 0.228)] {
                    let knee = |y: f32, d: f32| {
                        let kx = dx * d;
                        let z = -0.002
                            + 0.0295 * (1.0 - (kx / 0.026) * (kx / 0.026)).max(0.0).sqrt()
                            + 0.0012;
                        Vec3::new(x + kx, y, z)
                    };
                    self.crease(
                        &[
                            knee(y0, 1.15),
                            knee(mix(y0, y1, 0.4), 1.0),
                            knee(mix(y0, y1, 0.7), 0.92),
                            knee(y1, 0.80),
                        ],
                        0.0011,
                        knee_col,
                        a,
                        None,
                        |_| Vec3::Z,
                    );
                }
                if bare {
                    self.dress_leg(s, x, b);
                }
            }

            let corner = |ang: f32| {
                (ang.cos().abs().powf(2.8) + ang.sin().abs().powf(2.8)).powf(-1.0 / 2.8)
            };
            let turned = |p: V3| {
                let ang = s * 0.06;
                Vec3::new(
                    x + p.x * ang.cos() + p.z * ang.sin(),
                    p.y,
                    p.z * ang.cos() - p.x * ang.sin(),
                )
            };
            let shoe = |rows: &[(f32, f32, f32, f32)], col: V3| {
                let zs: Vec<f32> = rows.iter().map(|r| r.0).collect();
                let ws: Vec<f32> = rows.iter().map(|r| r.1).collect();
                let los: Vec<f32> = rows.iter().map(|r| r.2).collect();
                let his: Vec<f32> = rows.iter().map(|r| r.3).collect();
                let mut rings = Vec::with_capacity(31);
                for k in 0..=30 {
                    let u = k as f32 / 30.0;
                    let w = crate::core::mesh::curve_f32(&ws, u).max(0.0005);
                    let lo = crate::core::mesh::curve_f32(&los, u);
                    let hi = crate::core::mesh::curve_f32(&his, u);
                    let mid = (lo + hi) * 0.5;
                    rings.push(crate::core::mesh::Ring {
                        c: Vec3::new(0.0, mid, crate::core::mesh::curve_f32(&zs, u)),
                        side: Vec3::X,
                        out: Vec3::Y,
                        w,
                        front: (hi - mid).max(0.0005),
                        back: (mid - lo).max(0.0005),
                        color: col,
                    });
                }
                let mut m = crate::core::mesh::skin_rings(&rings, 36, |_, ang| corner(ang));
                for p in &mut m.points {
                    *p = turned(*p);
                }
                m
            };

            let upper = [
                (-0.042, 0.006, 0.010, 0.058),
                (-0.036, 0.0215, 0.008, 0.070),
                (-0.010, 0.0265, 0.008, 0.071),
                (0.016, 0.0300, 0.008, 0.062),
                (0.044, 0.0325, 0.008, 0.047),
                (0.066, 0.0300, 0.008, 0.035),
                (0.081, 0.0200, 0.008, 0.026),
                (0.087, 0.006, 0.010, 0.018),
            ];
            let sole_rows = [
                (-0.045, 0.010, 0.000, 0.012),
                (-0.038, 0.0235, 0.000, 0.012),
                (-0.008, 0.0290, 0.000, 0.012),
                (0.044, 0.0345, 0.000, 0.012),
                (0.068, 0.0318, 0.000, 0.012),
                (0.085, 0.0210, 0.000, 0.012),
                (0.091, 0.008, 0.000, 0.011),
            ];
            self.attach(shoe(&upper, self.tint.shoe), c, MaterialKind::Plain, Some(MaterialKind::Line));
            self.attach(shoe(&sole_rows, self.tint.sole), c, MaterialKind::Plain, Some(MaterialKind::Line));

            let over = |u: f32, z: f32, lift: f32| {
                let mut k = 0;
                while k < upper.len() - 2 && z > upper[k + 1].0 {
                    k += 1;
                }
                let f = (z - upper[k].0) / (upper[k + 1].0 - upper[k].0);
                let w = mix(upper[k].1, upper[k + 1].1, f);
                let hi = mix(upper[k].3, upper[k + 1].3, f);
                let mid = (0.008 + hi) * 0.5;
                let ang = std::f32::consts::FRAC_PI_2 - u * std::f32::consts::FRAC_PI_2;
                let g = corner(ang);
                turned(Vec3::new(
                    ang.cos() * (w * g + lift),
                    mid + ang.sin() * ((hi - mid) * g + lift),
                    z,
                ))
            };
            let up = |p: V3| Vec3::new((p.x - x) * 0.8, 0.03, 0.016);

            if self.dress_shoe(s, x, c, b, &shoe, &over) {
                continue;
            }
            // Loafers
            let strap_pts: Vec<V3> = [-0.98f32, -0.62, -0.3, 0.0, 0.3, 0.62, 0.98]
                .into_iter()
                .map(|u| over(u, 0.022, 0.0010))
                .collect();
            self.attach(
                strand(&strap_pts, &[(0.0075, 0.0024), (0.0075, 0.0024)], self.tint.shoe * 0.68, None, 30, 12, false, up),
                c,
                MaterialKind::Plain,
                Some(MaterialKind::Fine),
            );
            let seam: Vec<V3> = [
                over(-0.66, 0.034, 0.0008),
                over(-0.60, 0.050, 0.0008),
                over(-0.42, 0.064, 0.0008),
                over(0.0, 0.069, 0.0008),
                over(0.42, 0.064, 0.0008),
                over(0.60, 0.050, 0.0008),
                over(0.66, 0.034, 0.0008),
            ]
            .to_vec();
            self.attach(
                strand(&seam, &[(0.0014, 0.0011), (0.0014, 0.0011)], ink_color(), None, 30, 12, false, up),
                c,
                MaterialKind::Plain,
                None,
            );

            let shine = self.tint.shoe * 2.1;
            for (u0, z0, u1, z1, w) in [
                (-0.44f32, 0.0725f32, -0.10f32, 0.0775f32, 0.0018f32),
                (0.10, 0.0775, 0.24, 0.0765, 0.0013),
                (-0.34, 0.050, -0.16, 0.056, 0.0014),
                (s * 0.80, -0.022, s * 0.80, 0.006, 0.0016),
            ] {
                let pts: Vec<V3> = (0..4)
                    .map(|k| {
                        let f = k as f32 / 3.0;
                        over(mix(u0, u1, f), mix(z0, z1, f), 0.0010)
                    })
                    .collect();
                self.crease(&pts, w, shine, c, None, |p| {
                    Vec3::new((p.x - x) * 1.2, 0.02, 0.02)
                });
            }
            self.crease(
                &[
                    over(-0.36, 0.022, 0.0034),
                    over(-0.26, 0.022, 0.0036),
                    over(-0.16, 0.022, 0.0036),
                    over(-0.08, 0.022, 0.0034),
                ],
                0.0014,
                self.tint.shoe * 1.6,
                c,
                None,
                up,
            );
            self.attach(
                stack(
                    &[
                        (0.064, 0.0190, 0.022, 0.022),
                        (0.069, 0.0208, 0.024, 0.024),
                        (0.073, 0.0190, 0.022, 0.022),
                    ],
                    x,
                    -0.008,
                    self.tint.shoe * 0.84,
                    5,
                    28,
                ),
                c,
                MaterialKind::Plain,
                Some(MaterialKind::Fine),
            );
        }
    }

    fn build_skirt(&mut self) {
        let segments = 224usize;
        let pleats = 14.0f32;
        let mut m = Mesh::default();
        let long_top = self.style.top.long_top();
        let mut rows: Vec<(f32, f32, f32)> = if long_top {
            vec![(0.575, 0.082, 0.072), (0.545, 0.087, 0.077)]
        } else {
            vec![
                (0.600, 0.0785, 0.0735),
                (0.578, 0.0835, 0.0775),
                (0.556, 0.087, 0.080),
                (0.535, 0.0905, 0.082),
            ]
        };
        rows.extend([
            (0.50, 0.099, 0.088),
            (0.45, 0.110, 0.098),
            (0.40, 0.119, 0.106),
            (0.36, 0.123, 0.110),
            (0.333, 0.126, 0.113),
        ]);
        let fine = if long_top { 6usize } else { 10usize };
        let count = (rows.len() - 1) * fine + 1;
        let edging = if self.style.worn_hem {
            rgb(96.0, 58.0, 64.0)
        } else {
            self.tint.edging
        };
        let coat = self.style.top.coat();

        for i in 0..count {
            let k0 = (i / fine).min(rows.len() - 2);
            let part = (i - k0 * fine) as f32 / fine as f32;
            let above = rows[k0];
            let below = rows[k0 + 1];
            let r = (
                mix(above.0, below.0, part),
                mix(above.1, below.1, part),
                mix(above.2, below.2, part),
            );
            let t = i as f32 / (count - 1) as f32;
            for k in 0..segments {
                let a = k as f32 / segments as f32 * std::f32::consts::TAU;
                let f = (a / std::f32::consts::TAU * pleats) % 1.0;
                let fold = 1.0
                    + (smooth(0.0, 0.14, f) - f - 0.2)
                        * 0.075
                        * if long_top {
                            t
                        } else {
                            smooth(0.585, 0.34, r.0)
                        };
                let worn = if self.style.worn_hem && i == count - 1 {
                    0.0045 * (a * 23.0).sin() * (a * 9.0 + 1.0).sin()
                } else {
                    0.0
                };
                let tuck = if coat {
                    0.74
                } else if long_top {
                    1.0 - 0.18 * smooth(0.345, 0.45, r.0)
                } else {
                    1.0
                };
                m.points.push(Vec3::new(
                    a.cos() * r.1 * fold * tuck,
                    r.0 + (0.014 * a.cos() * a.cos() - 0.005) * t + worn,
                    a.sin() * r.2 * fold * tuck,
                ));
                let mut cloth = (self.tint.skirt_dark
                    + (self.tint.skirt - self.tint.skirt_dark) * smooth(0.05, 0.22, f))
                    * (1.0
                        + 0.16
                            * smooth(0.2, 0.5, f)
                            * smooth(0.95, 0.6, f)
                            * smooth(0.1, 0.7, t));
                cloth = self.style.bottom_pattern.on(cloth, a * 0.11, r.0);
                if r.0 < 0.3485 && r.0 > 0.3415 {
                    cloth = edging * (0.70 + 0.30 * smooth(0.05, 0.22, f));
                }
                if !long_top && r.0 > 0.5575 {
                    cloth = if r.0 < 0.5605 {
                        ink_color()
                    } else {
                        self.tint.skirt * 1.32
                    };
                }
                let stain = if self.style.worn_hem {
                    0.45 * smooth(0.55, 1.0, t) * smooth(-0.1, 0.8, (a * 3.0 + 0.6).sin())
                } else {
                    0.0
                };
                m.colors
                    .push(cloth + (rgb(104.0, 72.0, 62.0) - cloth) * stain);
                m.uvs.push(Vec2::new(0.0, fold - 1.0));
            }
        }
        let n = segments as u32;
        m.points.push(Vec3::new(0.0, 0.36, 0.0));
        m.colors.push(ink_color());
        m.uvs.push(Vec2::ZERO);
        let middle = (m.points.len() - 1) as u32;
        for i in 0..(count as u32 - 1) {
            for k in 0..n {
                let a = i * n + k;
                let b = i * n + (k + 1) % n;
                m.tris.extend_from_slice(&[a, b, a + n, b, b + n, a + n]);
            }
        }
        let low = (count as u32 - 1) * n;
        let under = m.points.len() as u32;
        for k in 0..segments {
            let p = m.points[low as usize + k] * Vec3::new(0.985, 1.0, 0.985)
                + Vec3::new(0.0, 0.002, 0.0);
            let uvy = m.uvs[low as usize + k].y - 0.02;
            m.points.push(p);
            m.colors.push(ink_color());
            m.uvs.push(Vec2::new(0.0, uvy));
        }
        for k in 0..n {
            m.tris
                .extend_from_slice(&[under + k, under + (k + 1) % n, middle]);
        }
        m.face_out();

        let mut below = m.clone();
        if !long_top {
            let first = ((0..count).filter(|&i| m.points[i * segments].y > 0.548).count()) as u32 * n;
            below.tris = m
                .tris
                .chunks_exact(3)
                .filter(|t| t[0] >= first && t[1] >= first && t[2] >= first)
                .flat_map(|t| [t[0], t[1], t[2]])
                .collect();
        }
        self.attach(below, self.hips, MaterialKind::Skirt, Some(MaterialKind::SkirtLine));
        if !long_top {
            let keep = (0..count).filter(|&i| m.points[i * segments].y > 0.515).count();
            let pts_len = keep * segments;
            let mut high = Mesh::default();
            high.points = m.points[..pts_len]
                .iter()
                .map(|&p| p - Vec3::new(0.0, 0.010, 0.0))
                .collect();
            high.colors = m.colors[..pts_len].to_vec();
            high.uvs = m.uvs[..pts_len].to_vec();
            let limit = keep as u32 * n;
            high.tris = m
                .tris
                .chunks_exact(3)
                .filter(|t| t[0] < limit && t[1] < limit && t[2] < limit)
                .flat_map(|t| [t[0], t[1], t[2]])
                .collect();
            self.skirt_top = true;
            self.attach(high, self.chest, MaterialKind::Plain, Some(MaterialKind::Line));
            self.skirt_top = false;
        }
        self.attach(
            stack(
                &[
                    (0.365, 0.03, 0.03, 0.03),
                    (0.39, 0.060, 0.050, 0.050),
                    (0.44, 0.064, 0.054, 0.054),
                    (0.5, 0.055, 0.048, 0.048),
                ],
                0.0,
                0.0,
                ink_color(),
                5,
                28,
            ),
            self.lining,
            MaterialKind::Plain,
            None,
        );
    }

    pub fn surface(&self, x: f32, y: f32, front: bool, lift: f32) -> V3 {
        let mut i = 0;
        while i < self.blouse.len() - 2 && y > self.blouse[i + 1].0 {
            i += 1;
        }
        let a = self.blouse[i];
        let b = self.blouse[i + 1];
        let t = ((y - a.0) / (b.0 - a.0)).clamp(0.0, 1.0);
        let w = mix(a.1, b.1, t);
        let d = if front {
            mix(a.2, b.2, t)
        } else {
            mix(a.3, b.3, t)
        };
        let x = x.clamp(-w * 0.985, w * 0.985);
        let u = x.abs() / w;
        let z = d * (1.0 - u * u).max(0.0).sqrt() + lift;
        Vec3::new(
            x + if x > 0.0 { 1.0 } else { -1.0 } * lift * u,
            y,
            if front { z } else { -z },
        )
    }

    pub(crate) fn panel(&self, c: [Vec2; 4], front: bool, lift: f32, color: V3) -> Mesh {
        let mut m = Mesh::default();
        let n = 12usize;
        for j in 0..=n {
            for i in 0..=n {
                let u = i as f32 / n as f32;
                let v = j as f32 / n as f32;
                let p = (c[0] * (1.0 - u) + c[1] * u) * (1.0 - v)
                    + (c[3] * (1.0 - u) + c[2] * u) * v;
                m.points.push(self.surface(p.x, p.y, front, lift));
                m.colors.push(color);
                m.uvs.push(Vec2::ZERO);
            }
        }
        let w = (n + 1) as u32;
        for j in 0..n as u32 {
            for i in 0..n as u32 {
                let a = j * w + i;
                m.tris
                    .extend_from_slice(&[a, a + 1, a + w, a + 1, a + w + 1, a + w]);
            }
        }
        let q = (m.points[1] - m.points[0]).cross(m.points[w as usize] - m.points[0]);
        if (q.z > 0.0) != front {
            for tri in m.tris.chunks_exact_mut(3) {
                tri.swap(1, 2);
            }
        }
        m
    }

    pub(crate) fn on(&self, x: f32, y: f32, lift: f32, front: bool) -> V3 {
        let h = y / 1025.0 - 0.010;
        let hy = if h > 0.545 {
            0.545 + (h - 0.545) / self.stretch
        } else {
            h
        };
        self.surface(x / 892.0, hy, front, lift)
    }

    pub(crate) fn sheet(
        &mut self,
        a: &[(f32, f32)],
        b: &[(f32, f32)],
        lift: f32,
        rows: u32,
        columns: u32,
        front: bool,
        color: impl Fn(f32, f32) -> V3,
    ) {
        let mut m = Mesh::default();
        let av: Vec<V3> = a.iter().map(|&(x, y)| Vec3::new(x, y, 0.0)).collect();
        let bv: Vec<V3> = b.iter().map(|&(x, y)| Vec3::new(x, y, 0.0)).collect();
        for j in 0..=rows {
            let v = j as f32 / rows as f32;
            let p = crate::core::mesh::curve(&av, v);
            let q = crate::core::mesh::curve(&bv, v);
            for i in 0..=columns {
                let c = p + (q - p) * (i as f32 / columns as f32);
                m.points.push(self.on(c.x, c.y, lift, front));
                m.colors.push(color(c.x, c.y));
                m.uvs.push(Vec2::ZERO);
            }
        }
        let w = columns + 1;
        let along = av[av.len() - 1] - av[0];
        let over = (bv[0] - av[0]) + (bv[bv.len() - 1] - av[av.len() - 1]);
        let flip = (over.x * along.y - over.y * along.x > 0.0) == front;
        for j in 0..rows {
            for i in 0..columns {
                let k = j * w + i;
                if flip {
                    m.tris
                        .extend_from_slice(&[k, k + 1, k + w, k + 1, k + w + 1, k + w]);
                } else {
                    m.tris
                        .extend_from_slice(&[k, k + w, k + 1, k + 1, k + w, k + w + 1]);
                }
            }
        }
        let fab = self.fabric();
        self.attach(m, self.chest, fab, None);
    }

    pub(crate) fn pen(&mut self, points: &[(f32, f32)], width: f32, lift: f32, color: V3, front: bool) {
        let path: Vec<V3> = points.iter().map(|&(x, y)| Vec3::new(x, y, 0.0)).collect();
        let pts: Vec<V3> = (0..=10)
            .map(|k| {
                let c = crate::core::mesh::curve(&path, k as f32 / 10.0);
                self.on(c.x, c.y, lift, front)
            })
            .collect();
        let fab = self.fabric();
        self.crease(&pts, width, color, self.chest, Some(fab), |p| {
            Vec3::new(p.x, 0.0, p.z)
        });
    }

    pub(crate) fn square_collar(&mut self, fill: V3, stripe: V3) {
        let b_fn = |body: &mut Self, a: f32, b: f32, c: f32, d: f32, lift: f32, col: V3| {
            let p = body.panel(
                [
                    Vec2::new(a, b),
                    Vec2::new(c, b),
                    Vec2::new(c, d),
                    Vec2::new(a, d),
                ],
                false,
                lift,
                col,
            );
            body.attach(p, body.chest, MaterialKind::Plain, None);
        };
        b_fn(self, -0.085, 0.737, 0.085, 0.626, 0.0035, ink_color());
        b_fn(self, -0.082, 0.737, 0.082, 0.629, 0.0050, fill);
        for (inset, w) in [(0.006f32, 0.004f32), (0.014, 0.004)] {
            b_fn(self, -0.082 + inset, 0.634 + inset, 0.082 - inset, 0.634 + inset - w, 0.0065, stripe);
            b_fn(self, -0.082 + inset, 0.725, -0.082 + inset + w, 0.634 + inset - w, 0.0065, stripe);
            b_fn(self, 0.082 - inset - w, 0.725, 0.082 - inset, 0.634 + inset - w, 0.0065, stripe);
        }
    }

    fn build_torso(&mut self) {
        let cloth = self.tint.cloth;
        let torso_m = self.shaded(stack(&self.blouse, 0.0, 0.0, cloth, 8, 48), |p| {
            (1.06
                - 0.16 * smooth(0.045, 0.092, p.x.abs())
                - 0.10 * smooth(0.60, 0.68, p.y)
                + 0.05 * smooth(0.60, 0.55, p.y))
                * self.drape(p, 0.64, 0.56, 0.07)
        });
        self.attach(torso_m, self.chest, MaterialKind::Plain, Some(MaterialKind::Line));
        let fold = cloth * 0.68;
        let folds = [
            (true, -0.084, 0.672, -0.070, 0.650, -0.050, 0.638, 0.0018),
            (true, 0.084, 0.674, 0.068, 0.654, 0.052, 0.644, 0.0018),
            (true, -0.087, 0.650, -0.078, 0.622, -0.070, 0.600, 0.0016),
            (true, 0.086, 0.648, 0.079, 0.618, 0.066, 0.594, 0.0017),
            (true, 0.006, 0.612, 0.015, 0.586, 0.030, 0.566, 0.0016),
            (true, -0.014, 0.590, -0.020, 0.574, -0.030, 0.562, 0.0012),
            (true, -0.074, 0.553, -0.062, 0.566, -0.044, 0.573, 0.0013),
            (true, 0.046, 0.553, 0.057, 0.572, 0.072, 0.584, 0.0014),
            (false, -0.084, 0.660, -0.066, 0.630, -0.044, 0.612, 0.0018),
            (false, 0.084, 0.662, 0.068, 0.634, 0.050, 0.618, 0.0018),
            (false, 0.026, 0.553, 0.040, 0.574, 0.060, 0.586, 0.0014),
            (false, -0.070, 0.553, -0.054, 0.568, -0.032, 0.576, 0.0013),
        ];
        for (front, x0, y0, x1, y1, x2, y2, w) in folds {
            let pts = [
                self.surface(x0, y0, front, 0.0006),
                self.surface((x0 + x1) * 0.5, (y0 + y1) * 0.5, front, 0.0009),
                self.surface(x1, y1, front, 0.0009),
                self.surface(x2, y2, front, 0.0006),
            ];
            self.crease(&pts, w, fold, self.chest, None, |p| Vec3::new(p.x, 0.0, p.z));
        }

        let knit = rgb(55.0, 57.0, 62.0);
        self.attach(
            stack(
                &[
                    (0.70, 0.038, 0.040, 0.042),
                    (0.720, 0.028, 0.032, 0.035),
                    (0.734, 0.0250, 0.029, 0.032),
                    (0.738, 0.022, 0.025, 0.028),
                ],
                0.0,
                0.0,
                knit,
                5,
                28,
            ),
            self.chest,
            MaterialKind::Plain,
            Some(MaterialKind::Line),
        );
        let mut neck = stack(
            &[
                (0.722, 0.0235, 0.0255, 0.027),
                (0.81, 0.0225, 0.0245, 0.027),
            ],
            0.0,
            0.0,
            skin_color() * Vec3::new(0.86, 0.80, 0.80),
            5,
            28,
        );
        if self.style.hair == crate::core::style::Hair::Original && !self.style.gathered() {
            for i in 0..neck.points.len() {
                if neck.points[i].z < -0.004 {
                    neck.colors[i] = self.tint.hair_dark;
                }
            }
        }
        self.attach(neck, self.chest, MaterialKind::Plain, Some(MaterialKind::Line));

        // Sailor collar and knit behind it
        let hem_fn = |x: f32| 766.0 - 0.0104 * x * x;
        self.sheet(
            &[(-27.0, 797.0), (-34.0, 777.0), (-27.0, 757.0), (-16.0, 742.0)],
            &[(27.0, 797.0), (34.0, 777.0), (27.0, 757.0), (16.0, 742.0)],
            0.0014,
            56,
            24,
            true,
            |x, y| cloth * 0.94 + (knit - cloth * 0.94) * smooth(-0.6, 0.6, y - hem_fn(x)),
        );
        self.pen(
            &[(-28.0, 758.0), (-14.0, 764.0), (0.0, 766.0), (14.0, 764.0), (28.0, 758.0)],
            0.0008,
            0.0020,
            ink_color(),
            true,
        );
        let red = red_color() * 1.10;
        for s in [-1.0f32, 1.0f32] {
            self.pen(&[(s * 26.0, 775.0), (s * 18.0, 773.5), (s * 10.0, 771.0)], 0.0004, 0.0020, ink_color(), true);
            let side = |q: &[(f32, f32)]| -> Vec<(f32, f32)> { q.iter().map(|&(x, y)| (s * x, y)).collect() };
            self.sheet(
                &side(&[(21.5, 799.0), (29.0, 790.0), (29.0, 777.0), (22.0, 759.0), (11.0, 739.0), (-0.5, 714.0)]),
                &side(&[(80.0, 788.0), (74.0, 769.0), (63.5, 750.5), (48.0, 735.0), (25.0, 721.8), (1.0, 711.5)]),
                0.0035,
                56,
                24,
                true,
                |_, _| ink_color(),
            );
            self.sheet(
                &side(&[(23.5, 797.0), (31.0, 789.0), (31.0, 777.0), (24.0, 760.0), (13.0, 740.0), (2.0, 717.0)]),
                &side(&[(78.0, 787.0), (72.0, 770.0), (62.0, 752.0), (47.0, 737.0), (24.0, 724.0), (3.5, 714.5)]),
                0.0050,
                56,
                24,
                true,
                |x, y| red * (1.0 - 0.30 * smooth(-1.0, 1.0, y - 766.0 - (x.abs() - 25.0).max(0.0) * 0.42)),
            );
            let band = [(67.0f32, 776.0f32), (56.0, 762.0), (43.0, 751.0), (25.0, 739.5), (8.5, 729.0)];
            let b_a: Vec<_> = band.iter().map(|&(x, y)| (x - 0.9, y + 1.5)).collect();
            let b_b: Vec<_> = band.iter().map(|&(x, y)| (x + 0.9, y - 1.5)).collect();
            let stripe_col = navy_dark() * 1.15;
            self.sheet(&side(&b_a), &side(&b_b), 0.0062, 56, 4, true, |_, _| stripe_col);
            self.pen(&side(&[(30.0, 789.0), (33.0, 792.0), (34.5, 796.0)]), 0.0005, 0.0062, ink_color(), true);
        }
        self.square_collar(red_color(), navy_dark());

        // Ribbon
        let brown = rgb(84.0, 68.0, 63.0);
        let z = 0.084f32;
        self.loose_fn = Some(LooseFn { knot: 0.655, end: 0.600 });
        let fab = self.fabric();
        let fab_line = self.fabric_line();
        for s in [-1.0f32, 1.0f32] {
            let loop_m = strand(
                &[
                    Vec3::new(0.0, 0.662, z),
                    Vec3::new(s * 0.034, 0.671, z - 0.002),
                    Vec3::new(s * 0.063, 0.664, z - 0.018),
                    Vec3::new(s * 0.052, 0.646, z - 0.009),
                    Vec3::new(s * 0.025, 0.652, z + 0.001),
                    Vec3::new(0.0, 0.661, z),
                ],
                &[(0.0030, 0.0016), (0.0036, 0.0016), (0.0030, 0.0016)],
                brown,
                None,
                30,
                12,
                false,
                |_| Vec3::new(0.0, 0.2, 1.0),
            );
            self.attach(loop_m, self.chest, fab, Some(fab_line));
            let tail_m = strand(
                &[
                    Vec3::new(0.0, 0.660, z),
                    Vec3::new(s * 0.012, 0.634, z + 0.005),
                    Vec3::new(s * 0.023, 0.600, z + 0.005),
                ],
                &[(0.0030, 0.0016), (0.0030, 0.0016)],
                brown,
                None,
                18,
                12,
                false,
                |_| Vec3::Z,
            );
            self.attach(tail_m, self.chest, fab, Some(fab_line));
        }
        let knot_m = ball(
            Vec3::new(0.0, 0.661, z + 0.003),
            Vec3::new(0.0075, 0.0075, 0.006),
            brown,
        );
        self.attach(knot_m, self.chest, fab, Some(fab_line));
        self.loose_fn = None;
    }

    fn build_arms(&mut self) {
        let palm = if self.style.gloves {
            rgb(50.0, 47.0, 52.0)
        } else {
            skin_color()
        };
        let puff = self.style.top.puff();
        let short = self.style.top.short_sleeves();
        let sleeve_colour = if short { skin_color() } else { self.tint.top };
        for i in 0..2 {
            let s = if i == 0 { -1.0f32 } else { 1.0f32 };
            let a = self.upper_arm[i];
            let b = self.fore_arm[i];
            let c = self.hand[i];
            let girdle = self.collar[i];
            let shoulder = Vec3::new(s * 0.084, 0.690, -0.002);
            let elbow = Vec3::new(s * 0.124, 0.570, 0.002);
            let wrist = Vec3::new(s * 0.139, 0.470, 0.010);
            self.set_joint(girdle, Vec3::new(s * 0.022, 0.700, -0.002), self.chest);
            self.set_joint(a, shoulder, girdle);
            self.set_joint(b, elbow, a);
            self.set_joint(c, wrist, b);

            let out = |_: V3| Vec3::Z;
            let upper = [
                shoulder + Vec3::new(-s * 0.012, 0.018, 0.0),
                shoulder + Vec3::new(s * 0.010, -0.02, 0.0),
                elbow,
                elbow + Vec3::new(s * 0.004, -0.022, 0.0),
            ];
            let upper_size = if short {
                [(0.012, 0.018), (0.027, 0.030), (0.0218, 0.0236), (0.012, 0.014)]
            } else {
                [
                    (0.012, 0.018),
                    (0.031, 0.035),
                    (0.0275 * puff, 0.031 * puff),
                    (0.012, 0.014),
                ]
            };
            let lower = [
                elbow + Vec3::new(-s * 0.004, 0.026, 0.0),
                elbow,
                Vec3::new(s * 0.134, 0.520, 0.005),
                wrist + Vec3::new(0.0, 0.018, 0.0),
                wrist + Vec3::new(0.0, 0.010, 0.0),
            ];
            let lower_size = if short {
                [
                    (0.006, 0.008),
                    (0.0212, 0.0230),
                    (0.0205, 0.0218),
                    (0.0160, 0.0150),
                    (0.0140, 0.0120),
                ]
            } else {
                [
                    (0.014, 0.016),
                    (0.0275 * puff, 0.031 * puff),
                    (0.0280 * puff, 0.0308 * puff),
                    (0.0250 * (1.0 + (puff - 1.0) * 0.6), 0.0275 * (1.0 + (puff - 1.0) * 0.6)),
                    (0.018, 0.020),
                ]
            };
            let bend = |p: V3| {
                1.0 + 0.075
                    * smooth(0.09, 0.0, (p.y - 0.575).abs())
                    * (p.y * 150.0 + (p.x - elbow.x) * s * 40.0 + p.z * 45.0).sin()
                    + 0.05 * smooth(0.66, 0.70, p.y)
            };

            let top = self.style.top;
            let top_pattern = self.style.top_pattern;
            let dyed = |mut m: Mesh, middle: &[V3]| -> Mesh {
                if top == crate::core::style::Top::Slipped {
                    for i in 0..m.points.len() {
                        if m.points[i].y > 0.640 {
                            m.colors[i] = jacket_color();
                        }
                    }
                    return m;
                }
                if top_pattern == crate::core::style::Pattern::Plain
                    || m.colors.is_empty()
                    || m.colors[0] == skin_color()
                    || matches!(
                        top,
                        crate::core::style::Top::Vest | crate::core::style::Top::Pinafore
                    )
                {
                    return m;
                }
                let mid = crate::core::mesh::curve(middle, 0.5);
                for i in 0..m.points.len() {
                    let p = m.points[i];
                    m.colors[i] =
                        top_pattern
                            .on(m.colors[i], (p.x - mid.x).atan2(p.z) * 0.032, p.y * 1.02);
                }
                m
            };

            if short {
                // A bare arm is one piece from the shoulder into the hand, so no seam shows at the elbow or wrist.
                let mut arm = strand(
                    &[
                        upper[0],
                        upper[1],
                        (shoulder + elbow) * 0.5,
                        elbow,
                        Vec3::new(s * 0.134, 0.520, 0.005),
                        wrist + Vec3::new(0.0, 0.014, 0.0),
                        wrist + Vec3::new(0.0, -0.006, 0.0),
                    ],
                    &[
                        (0.012, 0.018),
                        (0.026, 0.029),
                        (0.0238, 0.0262),
                        (0.0212, 0.0230),
                        (0.0200, 0.0212),
                        (0.0160, 0.0152),
                        (0.0130, 0.0118),
                    ],
                    skin_color(),
                    None,
                    72,
                    28,
                    false,
                    out,
                );
                arm.ink = arm.points.iter().map(|p| smooth(0.474, 0.494, p.y)).collect();
                let arm = self.shaded(arm, |_| 0.98);
                self.attach(arm, a, MaterialKind::Plain, Some(MaterialKind::Line));
            } else {
                let up_m = self.shaded(
                    dyed(
                        strand(&upper, &upper_size, sleeve_colour, None, 40, 28, false, out),
                        &upper,
                    ),
                    bend,
                );
                let lo_m = self.shaded(
                    dyed(
                        strand(&lower, &lower_size, sleeve_colour, None, 32, 28, false, out),
                        &lower,
                    ),
                    |p| (1.0 - 0.14 * smooth(0.508, 0.485, p.y)) * bend(p),
                );
                self.attach(up_m, a, MaterialKind::Plain, Some(MaterialKind::Line));
                self.attach(lo_m, b, MaterialKind::Plain, Some(MaterialKind::Line));
            }

            let sleeve_crease = |body: &mut Self,
                                 path: &[V3],
                                 size: &[(f32, f32)],
                                 from: (f32, f32),
                                 to: (f32, f32),
                                 width: f32,
                                 node: usize| {
                let ws: Vec<f32> = size.iter().map(|p| p.0).collect();
                let hs: Vec<f32> = size.iter().map(|p| p.1).collect();
                let points: Vec<V3> = (0..5)
                    .map(|k| {
                        let f = k as f32 / 4.0;
                        let t = mix(from.0, to.0, f);
                        let q = mix(from.1, to.1, f);
                        crate::core::mesh::curve(path, t)
                            + Vec3::new(
                                s * q.cos() * (crate::core::mesh::curve_f32(&ws, t) + 0.0007),
                                0.0,
                                q.sin() * (crate::core::mesh::curve_f32(&hs, t) + 0.0007),
                            )
                    })
                    .collect();
                let middle = crate::core::mesh::curve(path, (from.0 + to.0) * 0.5);
                let col = body.tint.top * 0.68;
                body.crease(&points, width, col, node, None, |p| {
                    Vec3::new(p.x - middle.x, 0.0, p.z - middle.z)
                });
            };
            if short {
                // A loose sleeve to above the elbow.
                let half = [
                    upper[0],
                    crate::core::mesh::curve(&upper, 0.20),
                    crate::core::mesh::curve(&upper, 0.38),
                    crate::core::mesh::curve(&upper, 0.56),
                    crate::core::mesh::curve(&upper, 0.565),
                ];
                let short_m = self.shaded(
                    dyed(
                        strand(
                            &half,
                            &[
                                (0.012, 0.018),
                                (0.0320, 0.0360),
                                (0.0345, 0.0390),
                                (0.0365, 0.0415),
                                (0.0240, 0.0270),
                            ],
                            self.tint.top,
                            None,
                            40,
                            36,
                            false,
                            out,
                        ),
                        &half,
                    ),
                    bend,
                );
                self.attach(short_m, a, MaterialKind::Plain, Some(MaterialKind::Line));
                let near = crate::core::mesh::curve(&upper, 0.52);
                let hem_pts: Vec<V3> = (0..=20)
                    .map(|k| {
                        let q = k as f32 / 20.0 * std::f32::consts::TAU;
                        near + Vec3::new(q.cos() * 0.0368, 0.0, q.sin() * 0.0418)
                    })
                    .collect();
                self.attach(
                    strand(&hem_pts, &[(0.0008, 0.0008), (0.0008, 0.0008)], self.tint.top * 0.62, None, 40, 6, false, |p| p - near),
                    a,
                    MaterialKind::Plain,
                    None,
                );
            } else {
                for f in [
                    (0.34f32, 2.7f32, 0.46f32, 1.5f32, 0.0017f32),
                    (0.42, 2.9, 0.58, 1.9, 0.0014),
                    (0.36, 3.6, 0.48, 4.7, 0.0016),
                    (0.66, 0.5, 0.60, 1.7, 0.0014),
                    (0.64, 5.8, 0.58, 4.8, 0.0013),
                ] {
                    sleeve_crease(self, &upper, &upper_size, (f.0, f.1), (f.2, f.3), f.4, a);
                }
                for f in [
                    (0.30f32, 2.6f32, 0.38f32, 1.3f32, 0.0016f32),
                    (0.40, 0.3, 0.34, 1.2, 0.0013),
                    (0.75, 0.9, 0.60, 0.7, 0.0015),
                    (0.75, 1.7, 0.62, 1.9, 0.0016),
                    (0.75, 2.5, 0.64, 2.4, 0.0013),
                    (0.75, 0.1, 0.63, -0.1, 0.0014),
                    (0.75, 4.2, 0.62, 4.0, 0.0015),
                    (0.75, 5.1, 0.63, 5.3, 0.0014),
                    (0.32, 3.8, 0.38, 4.9, 0.0014),
                ] {
                    sleeve_crease(self, &lower, &lower_size, (f.0, f.1), (f.2, f.3), f.4, b);
                }
                let cuff_rows: [(f32, f32, f32, f32); 4] = if self.man() {
                    [
                        (0.452, 0.020, 0.022, 0.022),
                        (0.454, 0.0246, 0.0275, 0.0275),
                        (0.485, 0.0250, 0.0280, 0.0280),
                        (0.488, 0.019, 0.021, 0.021),
                    ]
                } else {
                    [
                        (0.454, 0.017, 0.019, 0.019),
                        (0.456, 0.0212, 0.024, 0.024),
                        (0.485, 0.0222, 0.025, 0.025),
                        (0.488, 0.017, 0.019, 0.019),
                    ]
                };
                let cuff = stack(&cuff_rows, wrist.x, wrist.z, self.tint.cuff, 5, 28);
                self.attach(cuff, b, MaterialKind::Plain, Some(MaterialKind::Line));
            }
            if self.style.top == crate::core::style::Top::Track {
                for (path, size, node, r) in [
                    (&upper[..], &upper_size[..], a, (0.24f32, 0.66f32)),
                    (&lower[..], &lower_size[..], b, (0.25f32, 0.72f32)),
                ] {
                    let ws: Vec<f32> = size.iter().map(|p| p.0).collect();
                    let hs: Vec<f32> = size.iter().map(|p| p.1).collect();
                    for d in [-0.16f32, 0.16] {
                        let line_pts: Vec<V3> = (0..=6)
                            .map(|k| {
                                let t = mix(r.0, r.1, k as f32 / 6.0);
                                crate::core::mesh::curve(path, t)
                                    + Vec3::new(
                                        s * d.cos() * (crate::core::mesh::curve_f32(&ws, t) + 0.0006),
                                        0.0,
                                        d.sin() * (crate::core::mesh::curve_f32(&hs, t) + 0.0006),
                                    )
                            })
                            .collect();
                        self.attach(
                            strand(&line_pts, &[(0.0026, 0.0009), (0.0026, 0.0009)], rgb(218.0, 214.0, 206.0), None, 20, 8, false, |_| Vec3::new(s, 0.0, 0.0)),
                            node,
                            MaterialKind::Plain,
                            None,
                        );
                    }
                }
            }
            let at = |t: f32| crate::core::mesh::curve(&upper, t);
            self.finish_sleeve(s, wrist, a, b, at);
            self.finish_coat(s, wrist, a, b, at);
            let stripe_ys: &[f32] = match self.style.top {
                crate::core::style::Top::Sailor => &[0.466, 0.476],
                crate::core::style::Top::Scarf => &[0.465, 0.476],
                _ => &[],
            };
            let stripe_col = if self.style.top == crate::core::style::Top::Scarf {
                rgb(136.0, 54.0, 62.0)
            } else {
                red_color()
            };
            for &y in stripe_ys {
                self.attach(
                    stack(
                        &[
                            (y - 0.0036, 0.0222, 0.0250, 0.0250),
                            (y, 0.0236, 0.0264, 0.0264),
                            (y + 0.0036, 0.0222, 0.0250, 0.0250),
                        ],
                        wrist.x,
                        wrist.z,
                        stripe_col,
                        5,
                        28,
                    ),
                    b,
                    MaterialKind::Plain,
                    None,
                );
            }

            // Relaxed hand traced from the photo
            let h = |back: f32, y: f32, thumb: f32| {
                Vec3::new(wrist.x + s * back / 1000.0, y / 1000.0, wrist.z + thumb / 1000.0)
            };
            let flat = |_: V3| Vec3::X;
            let digits = [
                (12.5f32, 7.5f32, 5.0f32, 367.0f32, 1.0f32),
                (4.5, 7.0, 3.0, 361.0, 1.0),
                (-4.0, 5.5, 0.5, 366.0, 0.96),
                (-11.5, 4.0, -2.0, 378.0, 0.86),
            ];
            let bone = |p: V3| self.hand_size(i, self.slim_arm(p) * self.slim) - self.rest[&c];
            let mut kn = Vec::with_capacity(14);
            for d in digits {
                kn.push(bone(h(d.1, 409.0, d.0)));
                kn.push(bone(h(d.1 + 0.4, mix(409.0, d.3, 0.42), d.0)));
                kn.push(bone(h(mix(d.1, d.2, 0.6), mix(409.0, d.3, 0.72), d.0)));
            }
            kn.push(bone(h(-3.0, 442.0, 11.0)));
            kn.push(bone(h(-11.5, 417.0, 18.0)));
            self.knuckles[i] = kn;

            let hm = MaterialKind::Hand(i);
            let hl = MaterialKind::HandLine(i);
            self.attach(
                strand(
                    &[
                        h(1.0, 468.0, 0.0),
                        h(2.0, 446.0, 1.0),
                        h(3.5, 426.0, 1.0),
                        h(6.0, 408.0, 0.5),
                        h(6.0, 401.0, 0.5),
                    ],
                    &[
                        (0.0130, 0.0110),
                        (0.0155, 0.0122),
                        (0.0180, 0.0118),
                        (0.0175, 0.0072),
                        (0.0130, 0.0040),
                    ],
                    palm,
                    None,
                    24,
                    28,
                    false,
                    flat,
                ),
                c,
                hm,
                Some(hl),
            );
            for (n, (z, base, tip, end, sz)) in digits.iter().enumerate() {
                let dm = strand(
                    &[
                        h(*base, 414.0, *z),
                        h(*base + 0.8, mix(414.0, *end, 0.45), *z * 1.03),
                        h(mix(*base, *tip, 0.6), mix(414.0, *end, 0.8), *z * 0.98),
                        h(*tip, *end, *z * 0.92),
                    ],
                    &[
                        (0.0046 * sz, 0.0052 * sz),
                        (0.0045 * sz, 0.0043 * sz),
                        (0.0036 * sz, 0.0034 * sz),
                        (0.0012, 0.0012),
                    ],
                    palm,
                    None,
                    30,
                    16,
                    false,
                    flat,
                )
                .swinging(|_| (n + 1) as f32);
                self.attach(dm, c, hm, Some(hl));
            }
            let th = strand(
                &[
                    h(-1.0, 448.0, 9.0),
                    h(-7.0, 432.0, 15.0),
                    h(-11.5, 417.0, 18.0),
                    h(-14.5, 404.0, 18.0),
                    h(-15.5, 397.0, 17.5),
                ],
                &[
                    (0.0080, 0.0070),
                    (0.0072, 0.0066),
                    (0.0056, 0.0054),
                    (0.0046, 0.0044),
                    (0.0014, 0.0014),
                ],
                palm,
                None,
                22,
                18,
                false,
                flat,
            )
            .swinging(|_| 5.0);
            self.attach(th, c, hm, Some(hl));
        }
    }

    fn build_head(&mut self) {
        let orig = self.style.hair == crate::core::style::Hair::Original;
        let mut rows: Vec<(f32, f32, [f32; 2], [f32; 2])> = if self.man() {
            vec![
                (0.7730, 0.0190, [0.064, -0.028], [0.068, -0.020]),
                (0.7760, 0.0345, [0.070, -0.010], [0.074, -0.008]),
                (0.7840, 0.0490, [0.0765, 0.020], [0.081, 0.006]),
                (0.7940, 0.0610, [0.0825, 0.050], [0.087, 0.022]),
                (0.8070, 0.0700, [0.087, 0.070], [0.0895, 0.038]),
            ]
        } else {
            vec![
                (0.7750, 0.0060, [0.064, -0.028], [0.068, -0.020]),
                (0.7775, 0.0205, [0.070, -0.010], [0.074, -0.008]),
                (0.7840, 0.0372, [0.0765, 0.020], [0.081, 0.006]),
                (0.7940, 0.0525, [0.0825, 0.050], [0.087, 0.022]),
                (0.8070, 0.0655, [0.087, 0.070], [0.0895, 0.038]),
            ]
        };
        rows.extend([
            (0.8220, 0.0745, [0.0895, 0.080], [0.0895, 0.055]),
            (0.8400, 0.0790, [0.091, 0.088], [0.090, 0.070]),
            (0.8600, 0.0800, [0.092, 0.095], [0.091, 0.086]),
            (0.9000, 0.0800, [0.090, 0.098], [0.092, 0.094]),
            (0.9400, 0.0700, [0.076, 0.085], [0.078, 0.083]),
            (0.9700, 0.0450, [0.048, 0.055], [0.048, 0.055]),
            (0.9820, 0.0060, [0.008, 0.010], [0.008, 0.010]),
        ]);
        let srows: Vec<_> = rows
            .iter()
            .map(|r| {
                let d = if orig { r.2 } else { r.3 };
                (r.0, r.1, d[0], d[1])
            })
            .collect();
        let mut m = stack(&srows, 0.0, 0.0, Vec3::ONE, 8, 96);
        for i in 0..m.points.len() {
            let mut p = m.points[i];
            if p.z > 0.0 {
                if !orig {
                    let d = p.y - 0.823;
                    let slope = if d > 0.0 {
                        (-d / 0.013).exp()
                    } else {
                        (-(d / 0.0065) * (d / 0.0065)).exp()
                    };
                    p.z += 0.015 * slope * (-(p.x / 0.0085) * (p.x / 0.0085)).exp();
                    m.points[i] = p;
                    m.uvs[i] = if p.z > 0.01 {
                        Vec2::new((p.x + 0.1) / 0.2, 1.0 - (p.y - 0.75) / 0.2)
                    } else {
                        Vec2::new(0.02, 0.98)
                    };
                    continue;
                }
                let u = p.x / 0.03;
                let v = (p.y - 0.818) / 0.012;
                p.z += 0.010 * (-(p.x / 0.009) * (p.x / 0.009) - v * v).exp()
                    - 0.001 * (-u * u).exp();
                m.points[i] = p;
            }
            m.uvs[i] = if p.z > 0.01 {
                Vec2::new((p.x + 0.1) / 0.2, 1.0 - (p.y - 0.75) / 0.2)
            } else {
                Vec2::new(0.02, 0.98)
            };
        }
        for p in &mut m.points {
            p.y += 0.024 * smooth(0.830, 0.778, p.y) * smooth(0.066, -0.010, p.z);
        }
        self.attach(m, self.head, MaterialKind::Face, Some(MaterialKind::Line));
        if !orig {
            for s in [-1.0f32, 1.0f32] {
                let c = Vec3::new(s * 0.086, 0.843, -0.026);
                let ear = strand(
                    &[
                        c + Vec3::new(-s * 0.003, -0.028, 0.006),
                        c + Vec3::new(-s * 0.001, -0.019, 0.005),
                        c + Vec3::new(0.0, 0.004, -0.001),
                        c + Vec3::new(0.0, 0.020, -0.005),
                        c + Vec3::new(-s * 0.002, 0.028, -0.006),
                    ],
                    &[
                        (0.002, 0.002),
                        (0.0070, 0.006),
                        (0.0125, 0.008),
                        (0.0115, 0.007),
                        (0.002, 0.002),
                    ],
                    skin_color(),
                    None,
                    28,
                    24,
                    false,
                    |_| Vec3::new(s, 0.0, 0.0),
                );
                self.attach(ear, self.head, MaterialKind::Plain, Some(MaterialKind::Line));
                self.crease(
                    &[
                        c + Vec3::new(s * 0.0088, -0.012, 0.001),
                        c + Vec3::new(s * 0.0092, 0.000, -0.005),
                        c + Vec3::new(s * 0.0088, 0.012, -0.007),
                        c + Vec3::new(s * 0.0080, 0.018, -0.001),
                        c + Vec3::new(s * 0.0078, 0.013, 0.005),
                    ],
                    0.0011,
                    skin_color() * Vec3::new(0.70, 0.54, 0.52),
                    self.head,
                    None,
                    |_| Vec3::new(s, 0.0, 0.0),
                );
            }
            return;
        }
        for s in [-1.0f32, 1.0f32] {
            self.attach(
                ball(
                    Vec3::new(s * 0.081, 0.838, -0.012),
                    Vec3::new(0.008, 0.021, 0.015),
                    skin_color(),
                ),
                self.head,
                MaterialKind::Plain,
                Some(MaterialKind::Line),
            );
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::style::Look;

    #[test]
    fn builds_all_eleven_people_and_sailor_cleanly() {
        let mut styles: Vec<(&str, Style)> = vec![("sailor", Style::sailor())];
        for look in Look::PEOPLE {
            styles.push((look.label(), look.style()));
        }
        for (name, style) in styles {
            let body = Body::new(style);
            assert!(!body.draw_parts.is_empty(), "{name} has no draw parts");
            for part in &body.draw_parts {
                assert!(
                    part.mesh.points.iter().all(|p| p.is_finite()),
                    "{name} has non-finite vertices in {:?}",
                    part.material
                );
                assert!(
                    part.mesh.normals.iter().all(|n| n.is_finite()),
                    "{name} has non-finite normals in {:?}",
                    part.material
                );
            }
        }
    }
}
