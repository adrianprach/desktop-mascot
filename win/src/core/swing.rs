use glam::{Quat, Vec3};

use crate::core::body::Body;
use crate::core::creature::world_orientation;
use crate::core::mesh::V3;
use crate::core::skin::SceneGraph;

/// How one group of locks (or the tie) hangs and settles.
#[derive(Clone, Copy, Debug)]
pub struct Group {
    /// Where the group hangs, from the neck.
    pub at: V3,
    pub stiff: f32,
    pub damp: f32,
    pub give: f32,
    /// How far it may press toward the head.
    pub inward: f32,
}

const fn group(at: V3, stiff: f32, damp: f32, give: f32, inward: f32) -> Group {
    Group {
        at,
        stiff,
        damp,
        give,
        inward,
    }
}

pub const HAIR: [Group; 8] = [
    group(Vec3::new(0.0, 0.02, -0.02), 90.0, 11.0, 0.5, 0.09), // 0 close to the head
    group(Vec3::new(0.0, 0.08, 0.11), 150.0, 13.0, 0.7, 0.010), // 1 fringe
    group(Vec3::new(-0.10, -0.06, 0.05), 96.0, 7.6, 0.9, 0.016), // 2, 3 before the ears
    group(Vec3::new(0.10, -0.06, 0.05), 84.0, 7.0, 0.9, 0.016),
    group(Vec3::new(-0.10, -0.10, -0.08), 62.0, 6.0, 1.0, 0.020), // 4, 5, 6 across the back
    group(Vec3::new(0.0, -0.10, -0.12), 72.0, 6.6, 1.0, 0.016),
    group(Vec3::new(0.10, -0.10, -0.08), 55.0, 5.6, 1.0, 0.020),
    group(Vec3::new(0.16, -0.10, -0.12), 44.0, 4.4, 1.35, 0.050), // 7 ponytail
];
const CLOTH: Group = group(Vec3::new(0.0, 0.05, 0.08), 78.0, 5.6, 0.7, 0.0);

/// How a joint is moving through the world, seen from the joint itself.
#[derive(Clone, Copy, Debug)]
struct Track {
    place: V3,
    turn: Quat,
    /// Which body it was last seen on. Another one starts from rest.
    seen: Option<u64>,
    speed: V3,
    spin: V3,
    up: V3,
}

impl Default for Track {
    fn default() -> Self {
        Self {
            place: Vec3::ZERO,
            turn: Quat::IDENTITY,
            seen: None,
            speed: Vec3::ZERO,
            spin: Vec3::ZERO,
            up: Vec3::Y,
        }
    }
}

impl Track {
    fn update(&mut self, graph: &SceneGraph, node: usize, whose: u64, base: V3, dt: f32) {
        self.moved(
            graph.world_position(node) + base,
            world_orientation(graph, node),
            whose,
            dt,
        );
    }

    fn moved(&mut self, p: V3, q: Quat, whose: u64, dt: f32) {
        let back = q.inverse();
        if self.seen == Some(whose) && dt > 0.0 {
            let mut d = q * self.turn.inverse();
            if d.w < 0.0 {
                d = -d;
            }
            self.speed = back * ((p - self.place) / dt);
            self.spin = back * (d.xyz() * 2.0 / dt);
        } else {
            self.speed = Vec3::ZERO;
            self.spin = Vec3::ZERO;
        }
        self.up = back * Vec3::Y;
        self.place = p;
        self.turn = q;
        self.seen = Some(whose);
    }

    /// Lag behind the motion, hang toward the floor when tilted, and fly outward in a spin.
    fn want(&self, g: &Group) -> V3 {
        let v = self.speed + self.spin.cross(g.at);
        let mut w = Vec3::new(-v.x * 0.055, -v.y * 0.02, -v.z * 0.055)
            - Vec3::new(self.up.x, 0.0, self.up.z) * 0.13;
        w += Vec3::new(g.at.x, 0.0, g.at.z)
            * (self.spin.y * self.spin.y * 0.012 + w.y.max(0.0) * 3.0).min(0.5);
        w * g.give
    }
}

/// Springs for whatever hangs loose. Each group of locks trails and settles in its own time; so does the tie, ribbon or scarf.
#[derive(Clone, Debug, Default)]
pub struct Swing {
    pub locks: [V3; 8],
    pub tie: V3,
    /// A push from her hand on the locks at screen left, 0 to 1.
    pub toss: f32,
    speeds: [V3; 8],
    tie_speed: V3,
    head: Track,
    chest: Track,
}

impl Swing {
    /// `whose` tells one body from the next (`SceneStage::generation`), so a new one does not start with a jolt.
    pub fn follow(&mut self, b: &Body, whose: u64, feet: V3, clock: f32, dt: f32) {
        self.head.update(&b.graph, b.head, whose, feet, dt);
        self.chest.update(&b.graph, b.chest, whose, feet, dt);
        self.settle(clock, dt);
    }

    /// One step of the springs, once `head` and `chest` are up to date.
    fn settle(&mut self, clock: f32, dt: f32) {
        for (i, g) in HAIR.iter().enumerate() {
            let phase = i as f32 * 0.9;
            let mut w = self.head.want(g)
                + Vec3::new(
                    (clock * 1.3 + phase).sin() * 0.003,
                    (clock * 0.9 + phase).sin() * 0.002,
                    (clock * 1.1 + phase).sin() * 0.002,
                );
            if g.at.x <= 0.0 && g.at.z < 0.1 && i > 1 {
                w += Vec3::new(-0.09, 0.07, -0.05) * self.toss * if i == 5 { 0.5 } else { 1.0 };
            }
            w = w.clamp(Vec3::new(-0.09, -0.02, -0.09), Vec3::new(0.09, 0.07, 0.09));
            self.speeds[i] += ((w - self.locks[i]) * g.stiff - self.speeds[i] * g.damp) * dt;
            self.locks[i] += self.speeds[i] * dt;
            // Rest against the head instead of passing through it.
            let out = Vec3::new(g.at.x, 0.0, g.at.z).normalize();
            let depth = -self.locks[i].dot(out);
            if depth > g.inward {
                self.locks[i] += out * (depth - g.inward);
                self.speeds[i] -= out * self.speeds[i].dot(out).min(0.0);
            }
        }
        let w = self.chest.want(&CLOTH);
        let w = Vec3::new(w.x, w.y * 0.4, w.z).clamp(
            Vec3::new(-0.022, -0.004, 0.0),
            Vec3::new(0.022, 0.016, 0.035),
        );
        self.tie_speed += ((w - self.tie) * CLOTH.stiff - self.tie_speed * CLOTH.damp) * dt;
        self.tie = (self.tie + self.tie_speed * dt)
            .clamp(Vec3::new(-0.03, -0.006, 0.0), Vec3::new(0.03, 0.02, 0.045));
        if self.tie.z == 0.0 {
            self.tie_speed.z = self.tie_speed.z.max(0.0); // it lies on her top
        }
        // Clear of the cloth beside it when it swings across.
        self.tie.z = self.tie.z.max(self.tie.x.abs() * 0.35);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const DT: f32 = 1.0 / 60.0;

    fn step(s: &mut Swing, whose: u64, p: V3, q: Quat, clock: f32) {
        s.head.moved(p, q, whose, DT);
        s.chest.moved(p, q, whose, DT);
        s.settle(clock, DT);
    }

    #[test]
    fn hangs_still_when_she_does() {
        let mut s = Swing::default();
        for i in 0..600 {
            step(&mut s, 1, Vec3::Y, Quat::IDENTITY, i as f32 * DT);
        }
        // Only the slight stirring of the air is left.
        assert!(s.locks.iter().all(|l| l.length() < 0.008));
        assert!(s.tie.length() < 0.002);
    }

    #[test]
    fn trails_behind_and_settles_again() {
        let mut s = Swing::default();
        let mut p = Vec3::Y;
        for i in 0..60 {
            p.x += 0.8 * DT;
            step(&mut s, 1, p, Quat::IDENTITY, i as f32 * DT);
        }
        assert!(s.locks[5].x < -0.02, "the back lags: {}", s.locks[5].x);
        for i in 0..600 {
            step(&mut s, 1, p, Quat::IDENTITY, i as f32 * DT);
        }
        assert!(s.locks.iter().all(|l| l.length() < 0.008));
    }

    #[test]
    fn stays_in_bounds_when_shaken() {
        let mut s = Swing::default();
        for i in 0..1200 {
            let t = i as f32 * DT;
            let p = Vec3::new((t * 9.0).sin() * 0.6, 1.0 + (t * 13.0).cos() * 0.4, 0.0);
            let q = Quat::from_rotation_y(t * 11.0) * Quat::from_rotation_z((t * 7.0).sin() * 0.5);
            step(&mut s, 1, p, q, t);
            for (l, g) in s.locks.iter().zip(&HAIR) {
                assert!(l.is_finite() && l.length() < 0.4);
                let out = Vec3::new(g.at.x, 0.0, g.at.z).normalize();
                assert!(-l.dot(out) <= g.inward + 1e-4, "a lock went into her head");
            }
            assert!(s.tie.x.abs() <= 0.0301 && s.tie.z >= s.tie.x.abs() * 0.35 - 1e-6);
        }
    }

    #[test]
    fn a_toss_moves_the_locks_at_screen_left() {
        let mut s = Swing {
            toss: 1.0,
            ..Swing::default()
        };
        for i in 0..90 {
            step(&mut s, 1, Vec3::Y, Quat::IDENTITY, i as f32 * DT);
        }
        assert!(s.locks[2].x < -0.05 && s.locks[2].y > 0.04);
        assert!(s.locks[4].x < -0.05);
        assert!(s.locks[5].y > 0.02 && s.locks[5].y < s.locks[4].y);
        assert!(s.locks[3].length() < 0.01 && s.locks[6].length() < 0.01);
        assert!(s.locks[1].length() < 0.01, "the fringe stays put");
    }

    #[test]
    fn another_body_starts_from_rest() {
        let mut s = Swing::default();
        step(&mut s, 1, Vec3::ZERO, Quat::IDENTITY, 0.0);
        step(&mut s, 2, Vec3::splat(5.0), Quat::IDENTITY, DT);
        assert_eq!(s.head.speed, Vec3::ZERO);
        step(
            &mut s,
            2,
            Vec3::splat(5.0) + Vec3::X * DT,
            Quat::IDENTITY,
            0.0,
        );
        assert!((s.head.speed.x - 1.0).abs() < 0.01);
    }
}
