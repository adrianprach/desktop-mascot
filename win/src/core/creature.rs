use std::collections::HashMap;

use glam::{EulerRot, Quat, Vec2, Vec3};

use crate::core::body::{Body, BuiltMesh, DrawPart, MaterialKind};
use crate::core::bram::Bram;
use crate::core::chair;
use crate::core::face::{self, Expression};
use crate::core::habits::Habit;
use crate::core::mesh::{Mesh, Ring, V3, mix, skin_rings, strand};
use crate::core::pose::Mode;
use crate::core::skin::SceneGraph;
use crate::core::style::{Gender, Style};

/// Beats a second of the built-in dance (`Mascot.beat`).
pub const BEAT: f32 = 1.9;

/// `Creature.ink`: `rgb(46, 34, 38)`.
pub const INK: V3 = Vec3::new(46.0 / 255.0, 34.0 / 255.0, 38.0 / 255.0);
/// `Creature.white`: `rgb(255, 252, 248)`.
pub const WHITE: V3 = Vec3::new(1.0, 252.0 / 255.0, 248.0 / 255.0);

// MARK: Shared by everything on joints

/// Orientation for SceneKit's `simdEulerAngles`: about X first, then Y, then Z (`Rz * Ry * Rx`).
pub fn euler(v: V3) -> Quat {
    Quat::from_euler(EulerRot::ZYX, v.z, v.y, v.x)
}

/// `simdWorldOrientation`. Exact as long as uneven scales sit only on the last joint of the chain.
pub fn world_orientation(graph: &SceneGraph, id: usize) -> Quat {
    let mut q = graph.nodes[id].orientation;
    let mut up = graph.nodes[id].parent;
    while let Some(p) = up {
        q = graph.nodes[p].orientation * q;
        up = graph.nodes[p].parent;
    }
    q.normalize()
}

/// A point on a joint, in the world (`simdConvertPosition(_, to: nil)`).
pub fn world_point(graph: &SceneGraph, id: usize, p: V3) -> V3 {
    graph.transform_from_root(id).transform_point3(p)
}

/// Things pop up with a little bounce: size from gone (0) to there (1).
pub fn pop(here: f32) -> f32 {
    if here >= 1.0 {
        1.0
    } else {
        let h = here - 1.0;
        1.0 + 2.7 * h * h * h + 1.7 * h * h
    }
}

/// Starts a mesh that more parts will be added to, so that every part keeps its own normals.
pub fn joined(first: &Mesh) -> Mesh {
    let mut m = Mesh::default();
    m.add(first);
    m
}

/// A round solid from `(height, radius, colour)`, turned about Y.
pub fn turned(rows: &[(f32, f32, V3)], segments: usize) -> Mesh {
    let rings: Vec<Ring> = rows
        .iter()
        .map(|&(y, r, color)| Ring {
            c: Vec3::new(0.0, y, 0.0),
            side: Vec3::X,
            out: Vec3::Z,
            w: r,
            front: r,
            back: r,
            color,
        })
        .collect();
    skin_rings(&rings, segments, |_, _| 1.0)
}

// MARK: Whoever is on screen

/// Everything a companion needs to know to pose itself. `Mascot` decides it all; the companion only decides how it looks on a body of its own.
#[derive(Clone, Copy, Debug)]
pub struct Moment {
    pub mode: Mode,
    pub habit: Habit,
    pub time: f32,
    pub clock: f32,
    pub dt: f32,
    /// From standing (0) to seated (1).
    pub seat: f32,
    /// On its own seat rather than the floor.
    pub raised: bool,
    /// Where the pointer is, from the head.
    pub look: Vec2,
    pub stride: f32,
    pub heading: f32,
    pub side: f32,
    pub pull: f32,
    pub crouch: f32,
    pub spin: f32,
    pub swing: f32,
    pub speed: Vec2,
    pub happy: bool,
    pub listening: bool,
}

impl Default for Moment {
    fn default() -> Self {
        Self {
            mode: Mode::Idle,
            habit: Habit::Sigh,
            time: 0.0,
            clock: 0.0,
            dt: 0.0,
            seat: 0.0,
            raised: false,
            look: Vec2::ZERO,
            stride: 0.0,
            heading: 1.0,
            side: 1.0,
            pull: 0.0,
            crouch: 0.0,
            spin: 0.0,
            swing: 0.0,
            speed: Vec2::ZERO,
            happy: false,
            listening: false,
        }
    }
}

/// Whoever is on screen, as far as deciding what to do goes: a person or a companion. Lengths are in body heights.
#[allow(clippy::large_enum_variant)]
pub enum BeingKind {
    Person(Body),
    Companion(Bram),
}

impl BeingKind {
    pub fn make(style: Style) -> Self {
        if style.gender == Gender::Companion {
            BeingKind::Companion(Bram::new(style)) // the only one so far
        } else {
            BeingKind::Person(Body::new(style))
        }
    }

    pub fn is_companion(&self) -> bool {
        matches!(self, BeingKind::Companion(_))
    }
    /// Her body, for whatever only makes sense on a person. A companion has none.
    pub fn body(&self) -> Option<&Body> {
        match self {
            BeingKind::Person(b) => Some(b),
            BeingKind::Companion(_) => None,
        }
    }
    pub fn body_mut(&mut self) -> Option<&mut Body> {
        match self {
            BeingKind::Person(b) => Some(b),
            BeingKind::Companion(_) => None,
        }
    }
    pub fn companion(&self) -> Option<&Bram> {
        match self {
            BeingKind::Person(_) => None,
            BeingKind::Companion(c) => Some(c),
        }
    }
    pub fn companion_mut(&mut self) -> Option<&mut Bram> {
        match self {
            BeingKind::Person(_) => None,
            BeingKind::Companion(c) => Some(c),
        }
    }

    pub fn style(&self) -> &Style {
        match self {
            BeingKind::Person(b) => &b.style,
            BeingKind::Companion(c) => &c.base.style,
        }
    }
    pub fn size(&self) -> f32 {
        match self {
            BeingKind::Person(b) => b.size(),
            BeingKind::Companion(c) => c.size(),
        }
    }
    /// The middle of the head, standing.
    pub fn brow(&self) -> f32 {
        match self {
            BeingKind::Person(b) => 0.83 * b.style.height.scale(),
            BeingKind::Companion(c) => c.brow(),
        }
    }
    /// The very top, standing.
    pub fn crown(&self) -> f32 {
        match self {
            BeingKind::Person(b) => (0.95 + b.style.headwear.tall()) * b.style.height.scale(),
            BeingKind::Companion(c) => c.crown(),
        }
    }
    /// How far the feet hang below the edge of a window when seated on it.
    pub fn hang(&self) -> f32 {
        match self {
            BeingKind::Person(b) => chair::TOP * b.size(),
            BeingKind::Companion(c) => c.hang(),
        }
    }
    /// The room needed above that edge.
    pub fn headroom(&self) -> f32 {
        match self {
            BeingKind::Person(b) => 0.70 * b.style.height.scale(),
            BeingKind::Companion(c) => c.headroom(),
        }
    }
    /// How high the hands or paws hold on to something above.
    pub fn holds_at(&self, pull: f32) -> f32 {
        match self {
            BeingKind::Person(b) => {
                let y = |i: usize| b.graph.world_position(b.hand[i]).y;
                (y(0) + y(1)) / 2.0 + mix(0.055, -0.020, (pull - 1.0).max(0.0))
            }
            BeingKind::Companion(c) => c.holds_at(pull),
        }
    }
    /// A new face, colour of eyes, height or nature on the same build. A style with another `build_key` is ignored: that needs `make`.
    pub fn restyle(&mut self, s: Style) {
        match self {
            BeingKind::Person(b) => {
                if s.build_key() != b.style.build_key() {
                    return;
                }
                b.style = s;
                let size = b.size();
                b.graph.nodes[b.root].scale = Vec3::splat(size);
                b.face_rgba = face::draw(&b.expression, &b.style);
                b.face_dirty = true;
            }
            BeingKind::Companion(c) => c.restyle(s),
        }
    }
    pub fn show(&mut self, e: Expression) {
        match self {
            BeingKind::Person(b) => b.show(e),
            BeingKind::Companion(c) => c.show(e),
        }
    }
    pub fn root_node(&self) -> usize {
        match self {
            BeingKind::Person(b) => b.root,
            BeingKind::Companion(c) => c.base.root,
        }
    }
    pub fn graph(&self) -> &SceneGraph {
        match self {
            BeingKind::Person(b) => &b.graph,
            BeingKind::Companion(c) => &c.base.graph,
        }
    }
    pub fn graph_mut(&mut self) -> &mut SceneGraph {
        match self {
            BeingKind::Person(b) => &mut b.graph,
            BeingKind::Companion(c) => &mut c.base.graph,
        }
    }
    pub fn draw_parts(&self) -> &[DrawPart] {
        match self {
            BeingKind::Person(b) => &b.draw_parts,
            BeingKind::Companion(c) => &c.base.draw_parts,
        }
    }
}

// MARK: A body with any joints at all

#[derive(Clone, Copy, Debug)]
pub struct HeldItem {
    pub node: usize,
    pub here: f32,
}

/// Parts are modelled standing and hung on their joint, and each kind of companion poses itself.
pub struct CreatureBase {
    pub style: Style,
    pub graph: SceneGraph,
    /// Stays on the floor.
    pub root: usize,
    /// The part that turns, bounces and is lifted.
    pub whole: usize,
    pub joints: HashMap<String, usize>,
    pub rest: HashMap<String, V3>,
    pub draw_parts: Vec<DrawPart>,
    pub held: HashMap<String, HeldItem>,
    pub face: Expression,
    pending: Vec<(String, MaterialKind, Mesh)>,
    turns: HashMap<String, V3>,
    shifts: HashMap<String, V3>,
    bases: HashMap<String, V3>,
    last: V3,
    bend: V3,
    bend_speed: V3,
}

impl CreatureBase {
    pub fn new(style: Style) -> Self {
        let mut graph = SceneGraph::default();
        let root = graph.add("root", None);
        let whole = graph.add("whole", Some(root));
        Self {
            style,
            graph,
            root,
            whole,
            joints: HashMap::new(),
            rest: HashMap::new(),
            draw_parts: Vec::new(),
            held: HashMap::new(),
            face: Expression::default(),
            pending: Vec::new(),
            turns: HashMap::new(),
            shifts: HashMap::new(),
            bases: HashMap::new(),
            last: Vec3::ZERO,
            bend: Vec3::ZERO,
            bend_speed: Vec3::ZERO,
        }
    }

    // MARK: Building

    pub fn joint(&mut self, name: &str, at: V3, parent: Option<&str>) -> usize {
        let (up, from) = match parent {
            Some(p) => (self.joints[p], self.rest[p]),
            None => (self.whole, Vec3::ZERO),
        };
        let j = self.graph.add("", Some(up));
        self.graph.nodes[j].position = at - from;
        self.joints.insert(name.to_string(), j);
        self.rest.insert(name.to_string(), at);
        j
    }

    fn materials(ink: bool) -> &'static [MaterialKind] {
        if ink {
            &[MaterialKind::Plain, MaterialKind::CreatureLine]
        } else {
            &[MaterialKind::Plain]
        }
    }

    /// One drawing per joint and material, as with `Body`.
    pub fn add(&mut self, mesh: Mesh, name: &str, ink: bool) {
        for &m in Self::materials(ink) {
            if let Some(p) = self.pending.iter_mut().find(|p| p.0 == name && p.1 == m) {
                p.2.add(&mesh);
            } else {
                self.pending.push((name.to_string(), m, joined(&mesh)));
            }
        }
    }

    /// Something it holds, there only while needed. `on` as `None` puts it on the floor.
    pub fn item(&mut self, name: &str, mesh: &Mesh, on: Option<&str>, ink: bool) -> usize {
        let node = match self.held.get(name) {
            Some(h) => h.node,
            None => {
                let up = on.map_or(self.root, |j| self.joints[j]);
                self.graph.add("", Some(up))
            }
        };
        self.graph.nodes[node].hidden = true;
        for &material in Self::materials(ink) {
            self.draw_parts.push(DrawPart {
                node,
                material,
                mesh: BuiltMesh::from_mesh(mesh, Vec3::ZERO),
                skinned: false,
            });
        }
        self.held
            .insert(name.to_string(), HeldItem { node, here: 0.0 });
        node
    }

    /// Turns everything added so far into drawings and sets the size of the whole figure.
    pub fn finish_build(&mut self, size: f32) {
        for (name, material, mesh) in std::mem::take(&mut self.pending) {
            self.draw_parts.push(DrawPart {
                node: self.joints[&name],
                material,
                mesh: BuiltMesh::from_mesh(&mesh, self.rest[&name]),
                skinned: false,
            });
        }
        self.graph.nodes[self.root].scale = Vec3::splat(size);
    }

    /// `power` 2 is an ellipsoid and more is squarer; `flat` cuts the bottom off.
    pub fn egg(c: V3, r: V3, colour: V3, power: f32, flat: f32) -> Mesh {
        let big = r.x.max(r.y).max(r.z);
        let (n, segments) = if big > 0.10 {
            (52, 72)
        } else if big > 0.04 {
            (26, 36)
        } else {
            (14, 20)
        };
        let rings: Vec<Ring> = (0..=n)
            .map(|i| {
                let a = i as f32 / n as f32 * std::f32::consts::PI;
                let s = a.sin().max(0.0001).powf(2.0 / power);
                let sign = if a.cos() > 0.0 { 1.0f32 } else { -1.0 };
                let y = -sign * a.cos().abs().powf(2.0 / power);
                Ring {
                    c: c + Vec3::new(0.0, y.max(flat - 1.0) * r.y, 0.0),
                    side: Vec3::X,
                    out: Vec3::Z,
                    w: (r.x * s).max(0.0006),
                    front: (r.z * s).max(0.0006),
                    back: (r.z * s).max(0.0006),
                    color: colour,
                }
            })
            .collect();
        skin_rings(&rings, segments, |_, a| {
            if power == 2.0 {
                1.0
            } else {
                (a.cos().abs().powf(power) + a.sin().abs().powf(power)).powf(-1.0 / power)
            }
        })
    }

    pub fn tube(p: &[V3], r: &[f32], c: V3, tip: Option<V3>) -> Mesh {
        let sizes: Vec<(f32, f32)> = r.iter().map(|&x| (x, x)).collect();
        strand(p, &sizes, c, tip, 20, 22, false, |_| {
            Vec3::new(0.01, 0.02, 1.0)
        })
    }

    pub fn fine(p: &[V3], w: f32, c: V3) -> Mesh {
        let sizes = [(w * 0.3, w * 0.3), (w, w), (w * 0.3, w * 0.3)];
        strand(p, &sizes, c, None, 14, 8, false, |_| Vec3::Z)
    }

    // MARK: Moving

    /// Ears, twigs and the like trail behind the head and settle: sideways, back and up.
    pub fn trailing(&self) -> V3 {
        self.bend
    }

    /// Ease a joint toward an angle.
    pub fn turn(&mut self, name: &str, to: V3, k: f32) {
        let now = self.turns.get(name).copied().unwrap_or(Vec3::ZERO);
        let v = now + (to - now) * k;
        self.turns.insert(name.to_string(), v);
        self.graph.nodes[self.joints[name]].orientation = euler(v);
    }

    /// Ease a joint toward a place away from where it was modelled.
    pub fn shift(&mut self, name: &str, to: V3, k: f32) {
        let j = self.joints[name];
        let now = self.shifts.get(name).copied().unwrap_or(Vec3::ZERO);
        let v = now + (to - now) * k;
        self.shifts.insert(name.to_string(), v);
        let here = self.graph.nodes[j].position;
        let base = *self.bases.entry(name.to_string()).or_insert(here);
        self.graph.nodes[j].position = base + v;
    }

    pub fn want(&mut self, name: &str, on: bool, dt: f32) {
        let Some(h) = self.held.get_mut(name) else {
            return;
        };
        let rate = if on { 3.5 } else { -5.0 };
        h.here = (h.here + rate * dt).clamp(0.0, 1.0);
        let n = &mut self.graph.nodes[h.node];
        n.hidden = h.here <= 0.0;
        n.scale = Vec3::splat(pop(h.here).max(0.01));
    }

    pub fn holding(&self) -> usize {
        self.held
            .values()
            .filter(|h| !self.graph.nodes[h.node].hidden)
            .count()
    }

    /// A soft spring, pushed by how fast the head moves as seen from the body. Call it after posing.
    pub fn step_spring(&mut self, dt: f32, speed: Vec2) {
        let head = self.joints.get("head").copied().unwrap_or(self.whole);
        let there = self.graph.world_position(head);
        let at = there + speed.extend(0.0) * dt;
        let v = if dt > 0.0 && self.last != Vec3::ZERO {
            (at - self.last) / dt
        } else {
            Vec3::ZERO
        };
        let seen = world_orientation(&self.graph, self.whole).inverse() * v;
        self.last = there;
        let goal = (seen * -0.35).clamp(Vec3::splat(-0.45), Vec3::splat(0.45));
        let dt = dt.min(1.0 / 30.0);
        self.bend_speed += ((goal - self.bend) * 90.0 - self.bend_speed * 7.0) * dt;
        self.bend = (self.bend + self.bend_speed * dt).clamp(Vec3::splat(-0.6), Vec3::splat(0.6));
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::core::mesh::rgb;
    use crate::core::style::Look;

    #[test]
    fn colours_match_the_swift_ones() {
        assert!((INK - rgb(46.0, 34.0, 38.0)).length() < 1e-6);
        assert!((WHITE - rgb(255.0, 252.0, 248.0)).length() < 1e-6);
    }

    #[test]
    fn euler_turns_about_x_first() {
        let v = euler(Vec3::new(0.3, 0.5, 0.7));
        let q =
            Quat::from_rotation_z(0.7) * Quat::from_rotation_y(0.5) * Quat::from_rotation_x(0.3);
        assert!(v.dot(q).abs() > 0.99999);
    }

    #[test]
    fn people_and_companions_stay_apart() {
        for look in [Look::Original, Look::Bram] {
            let companion = look.gender() == Gender::Companion;
            let b = BeingKind::make(look.style());
            assert_eq!(b.is_companion(), companion);
            assert_eq!(b.body().is_none(), companion);
            assert_eq!(b.companion().is_some(), companion);
            assert!(b.brow() < b.crown());
        }
    }
}
