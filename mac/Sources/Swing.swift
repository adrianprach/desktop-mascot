import SceneKit
import simd

/// Springs for whatever hangs loose. Each group of locks trails and settles in its own time; so does the tie, ribbon or scarf.
struct Swing {
    /// `at` is where the group hangs, from the neck. `inward` is how far it may press toward the head.
    struct Group { let at: V3, stiff: Float, damp: Float, give: Float, inward: Float }
    static let hair: [Group] = [
        Group(at: V3(0, 0.02, -0.02), stiff: 90, damp: 11, give: 0.5, inward: 0.09),       // 0 close to the head
        Group(at: V3(0, 0.08, 0.11), stiff: 150, damp: 13, give: 0.7, inward: 0.010),      // 1 fringe
        Group(at: V3(-0.10, -0.06, 0.05), stiff: 96, damp: 7.6, give: 0.9, inward: 0.016),  // 2, 3 before the ears
        Group(at: V3(0.10, -0.06, 0.05), stiff: 84, damp: 7.0, give: 0.9, inward: 0.016),
        Group(at: V3(-0.10, -0.10, -0.08), stiff: 62, damp: 6.0, give: 1, inward: 0.020),   // 4, 5, 6 across the back
        Group(at: V3(0, -0.10, -0.12), stiff: 72, damp: 6.6, give: 1, inward: 0.016),
        Group(at: V3(0.10, -0.10, -0.08), stiff: 55, damp: 5.6, give: 1, inward: 0.020),
        Group(at: V3(0.16, -0.10, -0.12), stiff: 44, damp: 4.4, give: 1.35, inward: 0.050)] // 7 ponytail
    private static let cloth = Group(at: V3(0, 0.05, 0.08), stiff: 78, damp: 5.6, give: 0.7, inward: 0)

    private(set) var locks = [V3](repeating: .zero, count: hair.count), tie = V3.zero
    /// A push from her hand on the locks at screen left, 0 to 1.
    var toss: Float = 0
    private var speeds = [V3](repeating: .zero, count: hair.count), tieSpeed = V3.zero
    private var head = Track(), chest = Track()

    /// How a joint is moving through the world, seen from the joint itself.
    private struct Track {
        var place = V3.zero, turn = Stance.still, seen: ObjectIdentifier?
        var speed = V3.zero, spin = V3.zero, up = V3(0, 1, 0)
        mutating func update(_ n: SCNNode, _ base: V3, _ dt: Float) {
            let m = n.simdWorldTransform, p = V3(m.columns.3.x, m.columns.3.y, m.columns.3.z) + base, q = n.simdWorldOrientation
            if seen == ObjectIdentifier(n) && dt > 0 {
                var d = q * turn.inverse
                if d.real < 0 { d = simd_quatf(vector: -d.vector) }
                speed = q.inverse.act((p - place) / dt); spin = q.inverse.act(d.imag * 2 / dt)
            } else { speed = .zero; spin = .zero }
            up = q.inverse.act(V3(0, 1, 0))
            place = p; turn = q; seen = ObjectIdentifier(n)
        }
    }

    mutating func follow(_ b: Body, at feet: V3, clock: Float, dt: Float) {
        head.update(b.head, feet, dt); chest.update(b.chest, feet, dt)
        /// Lag behind the motion, hang toward the floor when tilted, and fly outward in a spin.
        func want(_ t: Track, _ g: Group) -> V3 {
            let v = t.speed + simd_cross(t.spin, g.at)
            var w = V3(-v.x * 0.055, -v.y * 0.02, -v.z * 0.055) - V3(t.up.x, 0, t.up.z) * 0.13
            w += V3(g.at.x, 0, g.at.z) * min(0.5, t.spin.y * t.spin.y * 0.012 + max(0, w.y) * 3)
            return w * g.give
        }
        for (i, g) in Swing.hair.enumerated() {
            let phase = Float(i) * 0.9
            var w = want(head, g) + V3(sin(clock * 1.3 + phase) * 0.003, sin(clock * 0.9 + phase) * 0.002, sin(clock * 1.1 + phase) * 0.002)
            if g.at.x <= 0 && g.at.z < 0.1 && i > 1 { w += V3(-0.09, 0.07, -0.05) * toss * (i == 5 ? 0.5 : 1) }
            w = simd_clamp(w, V3(-0.09, -0.02, -0.09), V3(0.09, 0.07, 0.09))
            speeds[i] += ((w - locks[i]) * g.stiff - speeds[i] * g.damp) * dt
            locks[i] += speeds[i] * dt
            // Rest against the head instead of passing through it.
            let out = simd_normalize(V3(g.at.x, 0, g.at.z)), depth = -simd_dot(locks[i], out)
            if depth > g.inward {
                locks[i] += out * (depth - g.inward)
                speeds[i] -= out * min(0, simd_dot(speeds[i], out))
            }
        }
        var w = want(chest, Swing.cloth)
        w = simd_clamp(V3(w.x, w.y * 0.4, w.z), V3(-0.022, -0.004, 0), V3(0.022, 0.016, 0.035))
        tieSpeed += ((w - tie) * Swing.cloth.stiff - tieSpeed * Swing.cloth.damp) * dt
        tie = simd_clamp(tie + tieSpeed * dt, V3(-0.03, -0.006, 0), V3(0.03, 0.02, 0.045))
        if tie.z == 0 { tieSpeed.z = max(0, tieSpeed.z) }   // it lies on her top
        // Clear of the cloth beside it when it swings across.
        tie.z = max(tie.z, abs(tie.x) * 0.35)
    }
}
