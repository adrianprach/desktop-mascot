import SceneKit
import simd

/// Whoever is on screen, as far as deciding what to do goes: a person (`Body`) or a companion (`Creature`). Lengths are in body heights.
protocol Being: AnyObject {
    var root: SCNNode { get }
    var style: Style { get }
    var size: Float { get }
    /// The middle of the head and the very top, standing.
    var brow: CGFloat { get }
    var crown: CGFloat { get }
    /// How far the feet hang below the edge of a window when seated on it, and the room needed above that edge.
    var hang: CGFloat { get }
    var headroom: CGFloat { get }
    /// How high the hands or paws hold on to something above.
    func holdsAt(_ pull: Float) -> CGFloat
    /// For pressing buttons: how high the shoulder is, how far out from the middle, and how far a fingertip or paw reaches from it.
    var arm: (shoulder: Float, out: Float, long: Float, most: Float) { get }
    /// A new face, colour of eyes, height or nature on the same build.
    func restyle(_ s: Style)
    func show(_ e: Expression)
}

/// Everything a companion needs to know to pose itself. `Mascot` decides it all; the companion only decides how it looks on a body of its own.
struct Moment {
    var mode = Mode.idle, habit = Habit.sigh
    var time: Float = 0, clock: Float = 0, dt: Float = 0
    var seat: Float = 0        // from standing (0) to seated (1)
    var raised = false         // on its own seat rather than the floor
    var look = SIMD2<Float>(0, 0)   // where the pointer is, from the head
    var stride: Float = 0, heading: Float = 1, side: Float = 1
    var pull: Float = 0, crouch: Float = 0, spin: Float = 0, swing: Float = 0
    var speed = SIMD2<Float>(0, 0)
    var aim: Float = 0, touch: Float = 0, stage = Poke.Stage.press, flip: Float = 0   // how the arm points at a button, when it gets there, and the moves before that
    var happy = false, listening = false
}

/// A body with any joints at all. Parts are modelled standing and hung on their joint, and each kind of companion poses itself in `pose`.
class Creature: Being {
    private(set) var style: Style
    /// `root` stays on the floor. `whole` is the part that turns, bounces and is lifted.
    let root = SCNNode(), whole = SCNNode()
    private(set) var joints: [String: SCNNode] = [:], rest: [String: V3] = [:]
    private var parts: [(joint: String, material: SCNMaterial, mesh: Mesh)] = []
    private let paint = Body.toon(""), line = Body.outline("", width: 0.0036)
    private(set) var held: [String: (node: SCNNode, here: Float)] = [:]
    private var turns: [String: V3] = [:], shifts: [String: V3] = [:]
    private var last = V3.zero, bend = V3.zero, bendSpeed = V3.zero
    private(set) var face = Expression()

    static func make(_ style: Style) -> Creature { Bram(style) }   // the only one so far
    init(_ style: Style) {
        self.style = style
        root.addChildNode(whole)
        build()
        for p in parts {
            let g = p.mesh.geometry(origin: rest[p.joint]!, outline: p.material.cullMode == .front); g.materials = [p.material]
            joints[p.joint]!.addChildNode(SCNNode(geometry: g))
        }
        parts = []; root.simdScale = V3(repeating: size); show(face)
    }

    // MARK: For each companion to fill in

    var size: Float { style.height.scale }
    var brow: CGFloat { 0.6 * CGFloat(size) }
    var crown: CGFloat { 0.9 * CGFloat(size) }
    var hang: CGFloat { 0.06 * CGFloat(size) }
    var headroom: CGFloat { crown }
    func holdsAt(_ pull: Float) -> CGFloat { 0 }
    var arm: (shoulder: Float, out: Float, long: Float, most: Float) { (0.45 * size, 0.15 * size, 0.27 * size, 1.75) }
    /// Half its width, for clicks.
    var girth: CGFloat { 0.2 * CGFloat(size) }
    /// How far the head comes down when it sits. Less than nothing on a seat that lifts it.
    func sunk(_ seat: Float, raised: Bool) -> CGFloat { 0 }
    /// Pace in body heights a second, steps a second (in radians) and how far each leg swings.
    var gait: (speed: Float, steps: Float, reach: Float) { (0.2, 6, 0.4) }
    func build() {}
    func pose(_ m: Moment, _ e: inout Expression) {}
    func express(_ e: Expression) {}
    /// Where it holds a clock up, in the world.
    var clockAt: V3 { .zero }

    // MARK: Being

    func restyle(_ s: Style) { guard s.build == style.build else { return }; style = s; root.simdScale = V3(repeating: size) }
    func show(_ e: Expression) { face = e; express(e) }

    // MARK: Building

    @discardableResult func joint(_ name: String, _ at: V3, _ parent: String? = nil) -> SCNNode {
        let j = SCNNode(); j.simdPosition = at - (parent.map { rest[$0]! } ?? .zero); (parent.map { joints[$0]! } ?? whole).addChildNode(j)
        joints[name] = j; rest[name] = at; return j
    }
    /// One drawing per joint and material, as with `Body`.
    func add(_ mesh: Mesh, _ name: String, ink: Bool = true) {
        for m in ink ? [paint, line] : [paint] {
            if let i = parts.firstIndex(where: { $0.joint == name && $0.material === m }) { parts[i].mesh.add(mesh) } else { var one = Mesh(); one.add(mesh); parts.append((name, m, one)) }
        }
    }
    /// Something it holds, there only while needed. `at` nil puts it on the floor.
    func item(_ name: String, _ mesh: Mesh, on where_: String?, ink: Bool = true) {
        let n = held[name]?.node ?? SCNNode(); n.isHidden = true
        for m in ink ? [paint, line] : [paint] { let g = mesh.geometry(origin: .zero, outline: m.cullMode == .front); g.materials = [m]; n.addChildNode(SCNNode(geometry: g)) }
        if n.parent == nil { (where_.map { joints[$0]! } ?? root).addChildNode(n) }
        held[name] = (n, 0)
    }
    static func egg(_ c: V3, _ r: V3, _ colour: V3, power: Float = 2, flat: Float = 0, paint: ((V3) -> V3)? = nil) -> Mesh {
        let big = max(r.x, max(r.y, r.z)), n = big > 0.10 ? 52 : big > 0.04 ? 26 : 14
        var rings: [Ring] = []
        for i in 0...n {
            let a = Float(i) / Float(n) * .pi, s = powf(max(0.0001, sin(a)), 2 / power), y = -(cos(a) > 0 ? 1 : -1) * powf(abs(cos(a)), 2 / power)
            rings.append(Ring(c: c + V3(0, max(y, flat - 1) * r.y, 0), side: V3(1, 0, 0), out: V3(0, 0, 1), w: max(0.0006, r.x * s), front: max(0.0006, r.z * s), back: max(0.0006, r.z * s), color: colour))
        }
        var m = skinRings(rings, segments: big > 0.10 ? 72 : big > 0.04 ? 36 : 20) { _, a in power == 2 ? 1 : powf(powf(abs(cos(a)), power) + powf(abs(sin(a)), power), -1 / power) }
        if let paint { for i in m.points.indices { m.colors[i] = paint((m.points[i] - c) / r) } }
        return m
    }
    static func tube(_ p: [V3], _ r: [Float], _ c: V3, tip: V3? = nil) -> Mesh { strand(p, r.map { ($0, $0) }, color: c, tip: tip, steps: 20, segments: 22) { _ in V3(0.01, 0.02, 1) } }
    static func fine(_ p: [V3], _ w: Float, _ c: V3) -> Mesh { strand(p, [(w * 0.3, w * 0.3), (w, w), (w * 0.3, w * 0.3)], color: c, steps: 14, segments: 8) { _ in V3(0, 0, 1) } }
    static let ink = rgb(46, 34, 38), white = rgb(255, 252, 248)

    // MARK: Moving

    /// Ears, twigs and the like trail behind the head and settle: sideways, back and up.
    var trailing: V3 { bend }

    /// Ease a joint toward an angle, and toward a place away from where it was modelled.
    func turn(_ name: String, _ to: V3, _ k: Float) { let now = turns[name] ?? .zero, v = now + (to - now) * k; turns[name] = v; joints[name]!.simdEulerAngles = v }
    func shift(_ name: String, _ to: V3, _ k: Float) { let now = shifts[name] ?? .zero, v = now + (to - now) * k; shifts[name] = v; joints[name]!.simdPosition = base(name) + v }
    private var bases: [String: V3] = [:]
    private func base(_ name: String) -> V3 { if let b = bases[name] { return b }; let b = joints[name]!.simdPosition; bases[name] = b; return b }
    func want(_ name: String, _ on: Bool, _ dt: Float) {
        guard var h = held[name] else { return }
        h.here = max(0, min(1, h.here + (on ? 3.5 : -5) * dt)); held[name] = h; h.node.isHidden = h.here <= 0
        h.node.simdScale = V3(repeating: max(0.01, h.here >= 1 ? 1 : 1 + 2.7 * powf(h.here - 1, 3) + 1.7 * powf(h.here - 1, 2)))
    }
    var holding: Int { held.values.filter { !$0.node.isHidden }.count }

    func act(_ m: Moment, _ e: inout Expression) {
        pose(m, &e)
        // A soft spring, pushed by how fast the head moves as seen from the body.
        let head = joints["head"] ?? whole, at = head.simdWorldPosition + V3(m.speed.x, m.speed.y, 0) * m.dt
        let v = m.dt > 0 && last != .zero ? (at - last) / m.dt : .zero, seen = whole.simdWorldOrientation.inverse.act(v)
        last = head.simdWorldPosition
        let goal = simd_clamp(seen * -0.35, V3(repeating: -0.45), V3(repeating: 0.45)), dt = min(m.dt, 1 / 30)
        bendSpeed += ((goal - bend) * 90 - bendSpeed * 7) * dt; bend = simd_clamp(bend + bendSpeed * dt, V3(repeating: -0.6), V3(repeating: 0.6))
    }
}
