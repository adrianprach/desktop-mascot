use glam::{Mat4, Quat, Vec3, Vec4};

use crate::core::mesh::{smooth, V3};

/// Lightweight CPU scene-graph node matching SceneKit's `SCNNode` transforms.
#[derive(Clone, Debug)]
pub struct Node {
    pub name: &'static str,
    pub parent: Option<usize>,
    pub position: V3,
    pub orientation: Quat,
    pub scale: V3,
    pub hidden: bool,
}

impl Node {
    pub fn local_transform(&self) -> Mat4 {
        Mat4::from_scale_rotation_translation(self.scale, self.orientation, self.position)
    }
}

#[derive(Clone, Debug, Default)]
pub struct SceneGraph {
    pub nodes: Vec<Node>,
}

impl SceneGraph {
    pub fn add(&mut self, name: &'static str, parent: Option<usize>) -> usize {
        let id = self.nodes.len();
        self.nodes.push(Node {
            name,
            parent,
            position: Vec3::ZERO,
            orientation: Quat::IDENTITY,
            scale: Vec3::ONE,
            hidden: false,
        });
        id
    }

    /// Returns true if `id` or any of its ancestors is marked hidden.
    pub fn is_hidden(&self, id: usize) -> bool {
        let mut cur = Some(id);
        while let Some(idx) = cur {
            if self.nodes[idx].hidden {
                return true;
            }
            cur = self.nodes[idx].parent;
        }
        false
    }

    /// Transform relative to `root` (node 0).
    pub fn transform_from_root(&self, id: usize) -> Mat4 {
        let mut chain = Vec::new();
        let mut cur = id;
        loop {
            chain.push(cur);
            match self.nodes[cur].parent {
                Some(p) => cur = p,
                None => break,
            }
        }
        let mut m = Mat4::IDENTITY;
        for &idx in chain.iter().rev() {
            m *= self.nodes[idx].local_transform();
        }
        m
    }

    pub fn world_position(&self, id: usize) -> V3 {
        let m = self.transform_from_root(id);
        m.w_axis.truncate()
    }
}

/// Every joint at one moment (`Stance` in `mac/Sources/Motion.swift`).
#[derive(Clone, Debug)]
pub struct Stance {
    pub place: V3,
    pub turn: Quat,
    pub hips: Quat,
    pub waist: Quat,
    pub chest: Quat,
    pub neck: Quat,
    pub head: Quat,
    /// `[upper_arm L/R, fore_arm L/R, hand L/R, thigh L/R, shin L/R, foot L/R]`; 0 = screen left.
    pub limbs: [Quat; 12],
    pub skirt: V3,
    pub collar: [Quat; 2],
    pub twist: Vec4,
    pub wound: Vec4,
    pub fingers: [Vec4; 12],
}

impl Default for Stance {
    fn default() -> Self {
        let open = std::array::from_fn(|i| {
            Vec4::new(0.0, 0.0, 0.0, if i % 6 < 4 { 0.0 } else { 1.0 })
        });
        Self {
            place: Vec3::ZERO,
            turn: Quat::IDENTITY,
            hips: Quat::IDENTITY,
            waist: Quat::IDENTITY,
            chest: Quat::IDENTITY,
            neck: Quat::IDENTITY,
            head: Quat::IDENTITY,
            limbs: [Quat::IDENTITY; 12],
            skirt: Vec3::ZERO,
            collar: [Quat::IDENTITY; 2],
            twist: Vec4::ZERO,
            wound: Vec4::ZERO,
            fingers: open,
        }
    }
}

/// Helper joints that share out bends and twists (`Body.Helpers` in `Skin.swift`).
#[derive(Clone, Copy, Debug)]
pub struct Helpers {
    pub arm_half: usize,
    pub arm: [usize; 3],
    pub elbow_half: usize,
    pub fore: [usize; 3],
    pub knee_half: usize,
}

/// Matches `Body.part(_ q, _ t)` in `Skin.swift`.
pub fn part_quat(q: Quat, t: f32) -> Quat {
    let q = if q.w < 0.0 { -q } else { q };
    Quat::IDENTITY.slerp(q, t)
}

/// Matches `along(_ c, _ x, even:)` in `Skin.swift`.
pub fn along(chain: &[(usize, f32)], x: f32, even: bool) -> Vec<(usize, f32)> {
    if x <= chain[0].1 {
        return vec![(chain[0].0, 1.0)];
    }
    for w in chain.windows(2) {
        let (ja, xa) = w[0];
        let (jb, xb) = w[1];
        if x < xb {
            let t = if even {
                (x - xa) / (xb - xa)
            } else {
                smooth(xa, xb, x)
            };
            return vec![(ja, 1.0 - t), (jb, t)];
        }
    }
    vec![(chain[chain.len() - 1].0, 1.0)]
}
