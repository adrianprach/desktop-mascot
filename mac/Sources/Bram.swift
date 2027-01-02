import SceneKit
import simd

/// Bram, a bear cub the forest has grown over: moss on his head and back, twigs for antlers, two mushrooms. An original design, and it should stay one.
/// His arms have no elbows. Every pose says where his paws go, and the arms reach there.
final class Bram: Creature {
    override var size: Float { 0.93 * style.height.scale }
    override var brow: CGFloat { 0.63 * CGFloat(size) }
    override var crown: CGFloat { 0.95 * CGFloat(size) }
    override var hang: CGFloat { CGFloat(Bram.under * size) }
    override var headroom: CGFloat { 0.94 * CGFloat(size) }
    override var girth: CGFloat { 0.21 * CGFloat(size) }
    override var gait: (speed: Float, steps: Float, reach: Float) { (0.21, 7.0, 0.45) }
    /// The underside of his body, standing, and the top of his tree stump.
    static let under: Float = 0.066, stump: Float = 0.125, low: Float = 0.062

    override func sunk(_ seat: Float, raised: Bool) -> CGFloat { CGFloat((raised ? Bram.under - Bram.stump : Bram.low) * seat * size) }
    /// The middle of his paws when he hangs, for the edge they hold.
    override func holdsAt(_ pull: Float) -> CGFloat { CGFloat((joints["pawL"]!.simdWorldPosition.y + joints["pawR"]!.simdWorldPosition.y) / 2 - 0.012 * size) }

    override var arm: (shoulder: Float, out: Float, long: Float, most: Float) { (Bram.shoulder.y * size, Bram.shoulder.x * size, Bram.far * size, 1.75) }
    /// How far he stretches an arm to press something.
    private static let far: Float = 0.285
    private static let shoulder = V3(0.150, 0.455, 0.010), paw = V3(0.220, 0.290, 0.036)
    private var paws = [V3(-Bram.paw.x, Bram.paw.y, Bram.paw.z), Bram.paw]
    private var place = SIMD4<Float>(repeating: 0)   // turn, roll, lift and how squashed he is

    // MARK: Model

    override func build() {
        func egg(_ c: V3, _ r: V3, _ col: V3, power: Float = 2, flat: Float = 0, paint: ((V3) -> V3)? = nil) -> Mesh { Creature.egg(c, r, col, power: power, flat: flat, paint: paint) }
        let ink = Creature.ink, white = Creature.white
        let fur = style.topColour.tone ?? rgb(150, 104, 72), moss = style.skirtColour.tone ?? rgb(124, 146, 78)
        let deep = fur * V3(0.75, 0.73, 0.78), leafy = moss * V3(0.79, 0.92, 0.95), pale = rgb(234, 208, 172), wood = rgb(108, 82, 62), red = rgb(192, 82, 66)
        joint("hips", V3(0, 0.20, 0)); joint("belly", V3(0, 0.34, 0), "hips"); joint("head", V3(0, 0.50, 0.01), "belly")
        add(egg(V3(0, 0.245, 0), V3(0.200, 0.180, 0.180), fur), "hips"); add(egg(V3(0, 0.375, 0), V3(0.180, 0.190, 0.165), fur), "belly")
        add(egg(V3(0, 0.625, 0.020), V3(0.196, 0.165, 0.172), fur, power: 2.15), "head")
        add(egg(V3(0, 0.568, 0.172), V3(0.078, 0.056, 0.050), pale), "head")
        joint("nose", V3(0, 0.594, 0.220), "head"); add(egg(V3(0, 0.594, 0.220), V3(0.024, 0.016, 0.013), ink), "nose", ink: false)
        // Moss over the crown and down the back, with a scalloped edge.
        func mossy(_ c: V3, _ r: V3, _ from: Float, _ n: String, count: Int, back: Bool) {
            for i in 0..<count {
                let a = Float(i) / Float(count) * 2 * .pi, u = Float((i * 5) % 4) / 4, e = from + 0.10 * u; if back && cos(a) > 0.2 { continue }
                add(egg(c + V3(sin(a) * cos(e), sin(e), cos(a) * cos(e)) * r, V3(0.044, 0.030, 0.044) * (0.9 + 0.3 * u), i % 3 == 0 ? moss * 0.92 : moss), n)
            }
        }
        add(egg(V3(0, 0.668, 0.008), V3(0.188, 0.138, 0.168), moss, power: 2.15), "head"); mossy(V3(0, 0.625, 0.020), V3(0.186, 0.158, 0.160), 0.52, "head", count: 15, back: false)
        add(egg(V3(0, 0.400, -0.050), V3(0.166, 0.150, 0.132), moss), "belly"); mossy(V3(0, 0.375, -0.02), V3(0.176, 0.180, 0.158), -0.12, "belly", count: 15, back: true)
        // His mouth: shut, and open.
        joint("lips", V3(0, 0.562, 0.224), "head"); joint("mouth", V3(0, 0.556, 0.217), "head")
        add(Creature.fine([V3(0, 0.578, 0.226), V3(0, 0.562, 0.225)], 0.0045, ink), "head", ink: false)
        add(egg(V3(0, 0.548, 0.212), V3(0.021, 0.019, 0.012), rgb(98, 42, 44)), "mouth", ink: false); add(egg(V3(0, 0.540, 0.219), V3(0.012, 0.008, 0.007), rgb(212, 112, 108)), "mouth", ink: false)
        for s in [Float(-1), 1] {
            let q = s < 0 ? "L" : "R", eye = V3(s * 0.082, 0.634, 0.176)
            joint("eye" + q, eye, "head"); joint("shut" + q, eye, "head"); joint("glad" + q, eye, "head")
            add(egg(eye, V3(0.0175, 0.0215, 0.012), ink), "eye" + q, ink: false); add(egg(eye + V3(-0.005, 0.009, 0.011), V3(0.0055, 0.007, 0.004), white), "eye" + q, ink: false)
            func lid(_ way: Float) -> Mesh { Creature.fine([V3(s * 0.052, 0.633, 0.187), V3(s * 0.080, 0.633 + way, 0.181), V3(s * 0.108, 0.633, 0.166)], 0.0068, ink) }
            add(lid(-0.013), "shut" + q, ink: false); add(lid(0.018), "glad" + q, ink: false)
            add(Creature.fine([V3(0, 0.562, 0.225), V3(s * 0.014, 0.553, 0.223), V3(s * 0.028, 0.560, 0.218)], 0.0045, ink), "lips", ink: false)
            add(egg(V3(s * 0.128, 0.588, 0.146), V3(0.026, 0.015, 0.012), rgb(222, 140, 112)), "head", ink: false)
            joint("ear" + q, V3(s * 0.150, 0.715, 0.01), "head"); add(egg(V3(s * 0.166, 0.735, 0.010), V3(0.050, 0.050, 0.030), fur), "ear" + q); add(egg(V3(s * 0.166, 0.733, 0.032), V3(0.029, 0.029, 0.014), pale), "ear" + q, ink: false)
            // Twig antlers with a leaf or two.
            joint("twig" + q, V3(s * 0.070, 0.785, 0.01), "head")
            add(Creature.tube([V3(s * 0.066, 0.770, 0.01), V3(s * 0.086, 0.840, 0.008), V3(s * 0.112, 0.905, 0.0)], [0.013, 0.011, 0.007], wood), "twig" + q); add(Creature.tube([V3(s * 0.086, 0.838, 0.008), V3(s * 0.062, 0.868, 0.012), V3(s * 0.052, 0.900, 0.012)], [0.008, 0.007, 0.005], wood), "twig" + q)
            for (at, tip) in s < 0 ? [(V3(-0.112, 0.900, 0), V3(-0.170, 0.935, 0.006)), (V3(-0.052, 0.898, 0.012), V3(-0.030, 0.946, 0.014))] : [(V3(0.112, 0.900, 0), V3(0.158, 0.948, 0.006))] {
                add(strand([at, (at + tip) / 2 + V3(0, 0.006, 0), tip], [(0.004, 0.003), (0.019, 0.004), (0.002, 0.002)], color: leafy, steps: 24, segments: 16) { _ in V3(0.1, 0.2, 1) }, "twig" + q)
            }
            joint("arm" + q, Bram.shoulder * V3(s, 1, 1), "belly"); joint("paw" + q, Bram.paw * V3(s, 1, 1), "arm" + q)
            add(Creature.tube([V3(s * 0.138, 0.470, 0.008), V3(s * 0.188, 0.400, 0.018), V3(s * 0.214, 0.325, 0.030)], [0.050, 0.058, 0.056], fur), "arm" + q); add(egg(Bram.paw * V3(s, 1, 1), V3(0.058, 0.060, 0.056), deep), "paw" + q)
            joint("leg" + q, V3(s * 0.095, 0.130, 0.01), "hips"); add(Creature.tube([V3(s * 0.095, 0.150, 0.005), V3(s * 0.100, 0.090, 0.008), V3(s * 0.100, 0.045, 0.012)], [0.075, 0.074, 0.070], fur), "leg" + q)
            add(egg(V3(s * 0.102, 0.042, 0.040), V3(0.074, 0.046, 0.092), deep, flat: 0.10), "leg" + q)
        }
        joint("tail", V3(0, 0.200, -0.170), "hips"); add(egg(V3(0, 0.205, -0.195), V3(0.048, 0.046, 0.044), moss), "tail")
        // Two mushrooms between his antlers.
        joint("caps", V3(0, 0.785, 0.035), "head")
        for (x, y, z, r) in [(Float(-0.008), Float(0.795), Float(0.030), Float(0.034)), (0.030, 0.795, 0.052, 0.022)] {
            add(Creature.tube([V3(x, y - 0.01, z), V3(x + 0.004, y + r * 1.1, z)], [r * 0.36, r * 0.30], pale), "caps"); add(egg(V3(x + 0.005, y + r * 1.25, z), V3(r, r * 0.66, r), red, flat: 0.75), "caps")
            for a in [Float(0.2), 1.5, -1.0] { add(egg(V3(x + 0.005 + sin(a) * r * 0.62, y + r * 1.62, z + cos(a) * r * 0.62), V3(repeating: r * 0.17), white), "caps", ink: false) }
        }
        if style.scarf {
            let wool = style.extraColour.dot
            add(egg(V3(0, 0.484, 0.008), V3(0.166, 0.036, 0.156), wool, power: 2.4), "belly")
            add(strand([V3(0.062, 0.480, 0.150), V3(0.078, 0.420, 0.176), V3(0.082, 0.345, 0.186)], [(0.024, 0.016), (0.030, 0.014), (0.032, 0.012)], color: wool, tip: wool * 0.88, steps: 20, segments: 18) { _ in V3(0.2, 0.1, 1) }, "belly")
        }
        buildThings(wood: wood, leafy: leafy, pale: pale, red: red)
    }

    /// What he holds, and his seat.
    private func buildThings(wood: V3, leafy: V3, pale: V3, red: V3) {
        func turned(_ rows: [(Float, Float, V3)]) -> Mesh { skinRings(rows.map { Ring(c: V3(0, $0.0, 0), side: V3(1, 0, 0), out: V3(0, 0, 1), w: $0.1, front: $0.1, back: $0.1, color: $0.2) }, segments: 36) }
        let bark = rgb(126, 94, 70), cut = rgb(222, 188, 142)
        var m = turned([(0, 0.196, bark), (0.012, 0.186, bark), (0.03, 0.176, bark), (0.10, 0.172, bark), (0.118, 0.174, bark), (0.1185, 0.172, cut * 0.92), (0.1245, 0.160, cut), (0.125, 0.158, cut)])
        for i in m.points.indices where m.points[i].y < 0.118 { let a = atan2(m.points[i].x, m.points[i].z); let d = 1 + 0.035 * sin(a * 7) + 0.02 * sin(a * 13 + 1); m.points[i].x *= d; m.points[i].z *= d }
        for a in [Float(0.75), -1.1, 2.4] { m.add(Creature.egg(V3(sin(a) * 0.172, 0.110, cos(a) * 0.172), V3(0.040, 0.026, 0.026), leafy)) }
        item("stump", m, on: nil)
        // A big book, open toward him: two covers, and pages between them.
        m = Mesh(); for s in [Float(-1), 1] {
            let turn = simd_quatf(angle: s * -0.32, axis: V3(0, 1, 0)); var leaf = Mesh(); leaf.box(V3(s * 0.066, 0, 0), V3(0.066, 0.084, 0.0055), rgb(86, 108, 126)); leaf.box(V3(s * 0.062, 0, -0.010), V3(0.060, 0.077, 0.0055), rgb(244, 236, 218))
            for i in leaf.points.indices { leaf.points[i] = turn.act(leaf.points[i]) }
            var one = Mesh(); one.points = leaf.points; one.colors = leaf.colors; one.uvs = leaf.uvs; one.tris = leaf.tris; m.add(one)
        }
        m.add(strand([V3(0.052, 0.034, 0.028), V3(0.066, 0.004, 0.033), V3(0.074, -0.028, 0.036)], [(0.003, 0.002), (0.020, 0.003), (0.002, 0.002)], color: rgb(214, 178, 104), steps: 18, segments: 12) { _ in V3(0.3, 0, 1) })
        item("book", m, on: "belly")
        // A pot of honey.
        let clay = rgb(198, 128, 84), honey = rgb(236, 172, 62)
        m = turned([(-0.052, 0.036, clay), (-0.048, 0.046, clay), (-0.010, 0.058, clay), (0.026, 0.050, clay), (0.034, 0.044, clay), (0.038, 0.050, clay), (0.050, 0.050, clay), (0.052, 0.045, clay * 0.8), (0.046, 0.041, honey), (0.050, 0.010, honey)])
        m.add(Creature.egg(V3(0.030, 0.020, 0.040), V3(0.012, 0.028, 0.010), honey)); m.add(Creature.egg(V3(-0.002, 0.034, 0.049), V3(0.011, 0.016, 0.008), honey))
        item("honey", m, on: "belly")
        // An acorn, a little watering can, and the drops from it.
        m = turned([(-0.030, 0.0012, rgb(176, 124, 70)), (-0.026, 0.006, rgb(196, 142, 84)), (-0.012, 0.018, rgb(196, 142, 84)), (0.006, 0.0205, rgb(196, 142, 84)), (0.008, 0.0250, wood), (0.018, 0.0235, wood), (0.026, 0.014, wood), (0.028, 0.004, wood), (0.040, 0.003, wood), (0.041, 0.001, wood)])
        item("acorn", m, on: "belly")
        let tin = rgb(112, 154, 160)
        m = turned([(-0.036, 0.034, tin), (-0.034, 0.038, tin), (0.028, 0.034, tin), (0.034, 0.030, tin), (0.034, 0.024, tin * 0.7)])
        m.add(Creature.tube([V3(-0.030, -0.018, 0), V3(-0.062, 0.006, 0), V3(-0.088, 0.036, 0)], [0.009, 0.008, 0.007], tin)); m.add(Creature.egg(V3(-0.093, 0.041, 0), V3(0.017, 0.012, 0.015), tin * 0.9))
        m.add(Creature.tube([V3(0.030, 0.024, 0), V3(0.062, 0.022, 0), V3(0.060, -0.016, 0), V3(0.034, -0.024, 0)], [0.006, 0.006, 0.006, 0.006], tin * 0.9))
        for i in m.points.indices { m.points[i] *= 1.35 }
        item("can", m, on: "head")
        for i in 0..<4 { item("drop\(i)", Creature.egg(.zero, V3(0.0080, 0.0120, 0.0080), rgb(132, 190, 214)), on: "head") }
    }

    // MARK: Face

    override func express(_ e: Expression) {
        let shut = e.lid > 0.9 && !e.happy
        for q in ["L", "R"] {
            joints["glad" + q]!.isHidden = !e.happy; joints["shut" + q]!.isHidden = !shut; joints["eye" + q]!.isHidden = e.happy || shut
            joints["eye" + q]!.simdScale = V3(1 + 0.16 * Float(e.wide), (1 + 0.20 * Float(e.wide)) * (1 - 0.62 * Float(e.lid)), 1)
            shift("eye" + q, V3(Float(e.gaze.x) * 0.0075, Float(e.gaze.y) * 0.0065, 0), 1)
        }
        let open = Float(min(1.7, e.mouth))
        joints["mouth"]!.isHidden = open < 0.05; joints["mouth"]!.simdScale = V3(0.75 + 0.35 * open, 0.45 + 0.75 * open, 1)
        joints["lips"]!.isHidden = open > 0.45; joints["lips"]!.simdScale = V3(1 + 0.18 * Float(e.smile), 1 + 0.45 * Float(e.smile), 1)
    }

    // MARK: Pose

    /// Where he would like everything to be.
    private struct Shape {
        var yaw: Float = 0, roll: Float = 0, lift: Float = 0, squash: Float = 0
        var hips = V3.zero, belly = V3.zero, head = V3.zero   // bent forward, turned, tilted
        var leg = SIMD2<Float>(0, 0), out = SIMD2<Float>(0, 0), step = SIMD2<Float>(0, 0)   // swung, spread and lifted
        var paw = [V3(-Bram.paw.x, Bram.paw.y, Bram.paw.z), Bram.paw]
        var ears: Float = 0, tail: Float = 0
        /// A place for a paw as if it were the one on the right of the screen.
        mutating func put(_ i: Int, _ p: V3) { paw[i] = V3(i == 0 ? -p.x : p.x, p.y, p.z) }
        mutating func both(_ p: V3) { put(0, p); put(1, p) }
        /// The whole arm swung forward from the shoulder.
        mutating func swing(_ i: Int, _ a: Float) { put(i, Bram.shoulder + simd_quatf(angle: -a, axis: V3(1, 0, 0)).act(Bram.paw - Bram.shoulder)) }
        mutating func ease(_ i: Int, _ p: V3, _ k: Float) { let to = V3(i == 0 ? -p.x : p.x, p.y, p.z); paw[i] += (to - paw[i]) * k }
    }
    private static let mouth = V3(0.045, 0.528, 0.232), tummy = V3(0.075, 0.330, 0.186), up = V3(0.262, 0.655, 0.035), chest = V3(0.092, 0.392, 0.204)

    override func pose(_ m: Moment, _ e: inout Expression) {
        var t = Shape(), k = 1 - exp(-9 * m.dt)
        let c = m.clock, time = m.time, sit = m.seat, breath = sin(c * (m.mode == .sleep ? 1.4 : 2.1))
        func during(_ a: Float, _ b: Float, _ soft: Float = 0.5) -> Float { smooth(a, a + soft, time) * (1 - smooth(b, b + soft, time)) }
        t.squash = breath * 0.007
        t.both(Bram.paw + V3(0.002 + 0.003 * breath, 0, 0.004)); t.roll = sin(c * 0.8) * 0.010; t.head.z = sin(c * 0.7) * 0.025
        if [.idle, .wave, .sit, .chair, .ledge, .think, .hips, .behind, .own, .habit, .yawn].contains(m.mode) {
            // Head first, then the rest of him.
            let turn = atan2(m.look.x, 0.9)
            t.yaw = max(-0.5, min(0.5, turn * 0.42)); t.head.y = max(-0.5, min(0.5, turn * 0.45)); t.head.x = max(-0.28, min(0.20, -m.look.y * 0.32))
            func near(_ v: Float) -> Double { Double((max(-1, min(1, v * 1.4)) * 4).rounded() / 4) }
            e.gaze = SIMD2(near(m.look.x), near(m.look.y))
        }
        if sit > 0 && ![.held, .fall].contains(m.mode) {
            t.yaw = t.yaw * 0.4 + m.side * 0.38 * sit; t.head.y -= m.side * 0.22 * sit
            if ![.walk, .ledge].contains(m.mode) { for i in 0..<2 { t.ease(i, Bram.tummy + V3(0.055, -0.010, 0.004 + 0.004 * breath), sit) } }
        }
        switch m.mode {
        case .walk:
            // A waddle: his weight rolls onto the foot that is down.
            let s = sin(m.stride), o = cos(m.stride), g = gait
            t.yaw = m.heading * 1.12; t.leg = SIMD2(-s, s) * g.reach; t.step = SIMD2(max(0, o), max(0, -o)) * 0.026
            t.roll = -o * 0.085; t.head = V3(0.03, 0, o * 0.055); t.belly = V3(0.05, s * 0.10, 0); t.lift = 0.010 * abs(o)
            t.swing(0, s * 0.55); t.swing(1, -s * 0.55); t.ears = abs(o) * 0.12
            k = 1 - exp(-18 * m.dt)
        case .dash:
            // As fast as a bear cub goes: big rolling steps, arms pumping.
            let s = sin(m.stride), o = cos(m.stride)
            t.yaw = m.heading * 1.12; t.leg = SIMD2(-s, s) * 0.65; t.step = SIMD2(max(0, o), max(0, -o)) * 0.040
            t.roll = -o * 0.10; t.belly = V3(0.14, s * 0.12, 0); t.lift = 0.022 * abs(o); t.swing(0, s * 0.9); t.swing(1, -s * 0.9); t.ears = 0.25
            k = 1 - exp(-20 * m.dt)
        case .poke:
            let i = m.heading > 0 ? 0 : 1, out = smooth(m.touch - 0.15, m.touch - 0.05, time)
            t.yaw = m.heading * Poke.yaw; t.roll = 0; t.head = V3(max(-0.25, min(0.2, (.pi / 2 - m.aim) * 0.3)), 0, 0); t.squash = 0; t.tail = out; e.smile = 0.8
            switch m.stage {
            case .crouch: t.both(V3(0.24, 0.32, -0.02)); t.belly.x = 0.15
            case .up: t.both(V3(0.225, 0.62, 0.10)); t.leg = i == 0 ? SIMD2(-0.7, 0.4) : SIMD2(0.4, -0.7)
            case .kick: t.both(V3(0.20, 0.45, 0.20)); t.leg = SIMD2(-0.9, -0.7)
            case .flip: t.both(Bram.tummy); t.leg = SIMD2(repeating: -0.9); t.belly.x = 0.22; t.head.x = 0.2; t.squash = 0.06; t.ears = 0.3   // a furry ball
            case .slide: t.leg = SIMD2(repeating: -1.15); t.belly.x = -0.16; t.squash = 0.10; t.both(V3(0.29, 0.44, -0.02)); t.ears = 0.5; e.smile = 1   // on his bottom
            case .hop: let left = Int(time / Poke.hop) % 2 == 0; t.leg = left ? SIMD2(-0.8, 0.3) : SIMD2(0.3, -0.8); t.both(V3(0.28, 0.42, 0.05)); t.ears = -0.3
            case .dive: t.both(V3(0.17, 0.46, 0.27)); t.belly.x = 0.24; t.leg = i == 0 ? SIMD2(-0.6, 0.6) : SIMD2(0.6, -0.6); t.ears = 0.5; e.smile = 1
            case .windup: t.put(i, V3(0.20, 0.64, -0.06)); t.put(1 - i, V3(0.20, 0.42, 0.20)); t.belly.x = -0.14
            case .throwing:
                let rest = smooth(0.35, 0.7, time - Poke.windup)
                t.put(i, simd_mix(V3(0.16, 0.46, 0.28), Bram.paw, V3(repeating: rest))); t.put(1 - i, V3(0.25, 0.32, -0.03)); t.belly.x = 0.16 * (1 - rest); t.head.x = -0.12
            case .press: t.put(i, Bram.shoulder + V3(0, -cos(m.aim), sin(m.aim)) * (0.17 + (Bram.far - 0.17) * out)); t.put(1 - i, V3(0.27, 0.36, -0.03))
            }
            k = 1 - exp(-26 * m.dt)
        case .held:
            let s = sin(c * 7)
            t.both(V3(0.285, 0.505 + 0.012 * sin(c * 5), 0.050)); t.leg = SIMD2(-0.25 + s * 0.30, -0.25 - s * 0.30); t.out = SIMD2(repeating: 0.14); t.head.x = 0.12; t.ears = -0.25
        case .fall:
            t.both(V3(0.292, 0.570, 0.030)); t.leg = SIMD2(-0.45, -0.20); t.out = SIMD2(repeating: 0.20); t.ears = -0.35; k = 1 - exp(-15 * m.dt)
        case .wave:
            t.put(0, V3(0.300 + 0.038 * sin(c * 10), 0.610, 0.055)); t.belly.z = 0.05; t.head.z = 0.11; e.smile = 0.8; t.tail = 1
        case .stretch:
            let up = during(0, 2.2, 0.7)
            for i in 0..<2 { t.ease(i, Bram.up, up) }
            t.belly.x = -0.10 * up; t.head.x = -0.16 * up; t.squash = -0.055 * up; t.roll = sin(time * 3) * 0.05 * up; e.lid = up > 0.5 ? 1 : 0; e.mouth = up > 0.5 ? 0.6 : 0
        case .spin: t.both(V3(0.310, 0.440, 0.030)); t.ears = -0.3; e.smile = 1
        case .sulk: t.yaw = .pi * 0.94; t.head.x = 0.20; t.belly.x = 0.05; t.both(Bram.paw + V3(-0.015, -0.005, 0.02)); t.ears = 0.45
        case .sleep:
            t.belly.x = 0.12 + breath * 0.015; t.head = V3(0.26 + breath * 0.03, 0, 0.17); t.squash = breath * 0.014; t.ears = 0.35; e.lid = 1
            t.both(Bram.tummy + V3(0.010, 0.006, 0.004 + 0.005 * breath)); t.yaw = m.side * 0.38
        case .chair:
            // Up on his stump, feet swinging.
            let s = sin(c * 2.6) * smooth(0.9, 1, sit); t.leg = SIMD2(s, -s) * 0.16; t.head.z += sin(c * 1.3) * 0.04
        case .leap:
            t.yaw = .pi; t.both(time > 0.25 ? V3(0.225, 0.700, 0.030) : V3(0.24, 0.32, -0.02)); t.leg = time > 0.35 ? SIMD2(-0.4, 0.1) : .zero; k = 1 - exp(-16 * m.dt)
        case .hang:
            // Seen from behind, his paws over the edge and his feet kicking.
            let a = min(1, m.pull), b = max(0, m.pull - 1), s = sin(c * 4) * (1 - b)
            t.yaw = .pi; t.both(simd_mix(simd_mix(V3(0.225, 0.700, 0.030), V3(0.250, 0.500, 0.060), V3(repeating: a)), V3(0.225, 0.270, 0.060), V3(repeating: b)))
            t.leg = SIMD2(repeating: -0.1 - 0.4 * a * (1 - b)) + SIMD2(s, -s) * 0.28; t.head.x = 0.10 * a; t.roll = s * 0.03; t.tail = 0.6; k = 1 - exp(-14 * m.dt)
        case .ledge:
            let on = smooth(0.9, 1, sit), s = sin(c * 2.8)
            t.yaw = m.side * 0.55; t.leg = SIMD2(s, -s) * 0.26 * on; t.both(V3(0.232, 0.262, 0.050)); t.roll = s * 0.014; t.head.z += sin(c * 1.4) * 0.07; e.smile = 0.5
        case .bow:
            let down = during(0.1, 1.6, 0.7)
            t.hips.x = 0.16 * down; t.belly.x = 0.28 * down; t.head.x = 0.02 * down; for i in 0..<2 { t.ease(i, Bram.tummy, down) }; e.lid = down > 0.5 ? 1 : 0
        case .think:
            t.put(0, V3(0.062, 0.488, 0.222)); t.put(1, Bram.tummy); t.head = V3(-0.05, 0.10, 0.12 + sin(c * 0.9) * 0.02); e.gaze = SIMD2(0.5, 0.75)
        case .hips: t.both(V3(0.206, 0.262, 0.085)); t.belly.x = -0.07; e.smile = 0.6
        case .behind: t.both(V3(0.150, 0.300, -0.160)); t.belly.x = 0.08; t.head.z = 0.10 * sin(c * 0.8); e.smile = 0.5
        case .own:
            // A hug: arms wide, rocking on his feet, and then wrapped round you, or as near as he can get.
            let wide = during(0.1, 2.0, 0.5), shut = during(2.1, 4.3, 0.45)
            for i in 0..<2 { t.ease(i, V3(0.322, 0.500 + 0.014 * sin(time * 9), 0.105), wide); t.ease(i, V3(0.052, 0.400, 0.212), shut) }
            t.roll = sin(time * 6) * 0.05 * wide + sin(time * 2.6) * 0.05 * shut; t.lift = abs(sin(time * 6)) * 0.014 * wide; t.head.x = 0.14 * shut - 0.05 * wide; t.head.z = 0.14 * shut
            t.squash = 0.03 * shut; t.tail = 1; e.smile = 1; e.happy = shut > 0.5; e.mouth = wide > 0.5 ? 0.5 : 0; k = 1 - exp(-13 * m.dt)
        case .yawn:
            let up = during(0.15, 2.3, 0.7), open = during(0.55, 2.0)
            t.ease(1, V3(0.085, 0.505, 0.236), up); t.head = V3(-0.20 * open + 0.12 * smooth(2.4, 3, time), t.head.y * 0.4, 0.07 * up); t.belly.x = -0.06 * open; t.squash = -0.03 * open; t.ears = 0.3 * open
            e.mouth = CGFloat((open * 1.7 * 5).rounded() / 5); e.lid = up > 0.35 ? 1 : 0
        case .dance:
            // Stamps from foot to foot, then paws in the air, then a spin and a bow.
            let b = time * Mascot.beat, sway = sin(b * .pi), on = smooth(0, 1, b) * (1 - smooth(18, 18.6, b)), raise = smooth(7.6, 8.6, b) * (1 - smooth(15.4, 16.2, b)), done = smooth(18, 18.6, b)
            t.roll = sway * 0.12 * on; t.step = SIMD2(max(0, -sway), max(0, sway)) * 0.050 * on; t.lift = abs(sway) * 0.016 * on; t.squash = (0.5 - abs(sway)) * 0.05 * on
            t.belly = V3(0.30 * done, sway * 0.16 * on, -sway * 0.05 * on); t.head = V3(0.12 * done + 0.05 * abs(sway) * on, 0, -sway * 0.12 * on)
            for i in 0..<2 {
                let s: Float = i == 0 ? sway : -sway
                t.ease(i, V3(0.205, 0.365 + 0.055 * s, 0.135), on * (1 - raise)); t.ease(i, Bram.up + V3(0.025 - 0.045 * s, 0.012 * s, 0), raise)
            }
            if b > 16 && b < 18 { t.both(V3(0.310, 0.440, 0.030)) }
            t.tail = 1; e.smile = 0.8; e.mouth = raise > 0.5 ? 0.4 : 0; e.happy = done > 0.5; k = 1 - exp(-15 * m.dt)
        case .habit: fidget(m, &t, &e, during)
        case .idle, .sit, .routine: break
        }
        if m.listening && [.idle, .sit, .chair].contains(m.mode) { t.head.x += 0.05 * sin(c * 2 * .pi * 1.5); t.roll += sin(c * .pi * 1.5) * 0.02 }
        if m.happy { t.head.z = sin(c * 5) * 0.13; t.head.x = 0.08; t.tail = 1; t.ears = 0.15; e.happy = true; e.smile = 1 }

        // Seated: down on the floor with his legs out in front, or lifted by the stump that grows under him.
        let grow = m.raised ? smooth(0, 0.55, sit) : 0, fold = m.raised ? smooth(0.45, 1, sit) : sit, aloft = m.mode == .ledge
        let legs = SIMD2(repeating: -1.38 * fold) + t.leg * (m.mode == .ledge || m.mode == .chair ? 1 : 1 - fold) + (aloft ? SIMD2(repeating: 0.42 * fold) : .zero)
        let hop = m.raised ? sin(.pi * grow) * 0.03 : 0
        let floorLift = aloft ? 0 : m.raised ? Bram.stump * grow - Bram.under * fold + hop : -Bram.low * fold
        turn("hips", t.hips, k); turn("belly", t.belly + V3(m.crouch * 0.10, 0, 0), k)
        turn("head", t.head, k * 0.8)
        for (i, q) in ["L", "R"].enumerated() {
            let s: Float = i == 0 ? -1 : 1
            turn("leg" + q, V3(legs[i], s * 0.28 * fold, s * t.out[i] * (1 - fold)), min(1, k * 1.5)); shift("leg" + q, V3(0, t.step[i] - 0.005 * fold, 0.050 * fold), min(1, k * 1.5))
            // Ears fold back and twigs whip a little after his head. `ears` droops them; less than nothing pricks them up.
            let b = trailing
            joints["ear" + q]!.simdEulerAngles = V3(b.z * 0.9 + b.y * 0.5, 0, s * (-t.ears * 0.9 - b.y * 0.7) - b.x * 0.9)
            joints["twig" + q]!.simdEulerAngles = V3(b.z * 0.30, 0, -b.x * 0.30 + s * b.y * 0.12)
        }
        joints["caps"]!.simdEulerAngles = V3(trailing.z * 0.5, 0, -trailing.x * 0.5)
        turn("tail", V3(0, sin(c * 15) * 0.55 * t.tail, 0), 0.5)
        for i in 0..<2 { paws[i] += (t.paw[i] - paws[i]) * min(1, k * 1.1); reach(i, paws[i]) }

        let goal = SIMD4(t.yaw, t.roll, t.lift, t.squash); place += (goal - place) * SIMD4(k * 0.65, k, k, k)
        let squash = place[3] + m.crouch * 0.15
        whole.simdScale = V3(1 + squash * 0.55, 1 - squash, 1 + squash * 0.55)
        // Carried, he swings from the scruff of his neck.
        let from = V3(0, 0.66, 0), swinging = simd_quatf(angle: m.swing, axis: V3(0, 0, 1)), turnQ = simd_quatf(angle: place[1], axis: V3(0, 0, 1)) * simd_quatf(angle: place[0] + m.spin, axis: V3(0, 1, 0))
        whole.simdOrientation = swinging * turnQ
        whole.simdPosition = from - swinging.act(from) + V3(0, place[2] + floorLift, 0)
        if m.flip != 0 { let over = simd_quatf(angle: m.flip, axis: V3(1, 0, 0)), middle = V3(0, 0.42, 0), was = whole.simdOrientation; whole.simdOrientation = was * over; whole.simdPosition += was.act(middle - over.act(middle)) }
        if let s = held["stump"] {
            s.node.isHidden = grow <= 0 || m.mode == .held || m.mode == .fall
            s.node.simdScale = V3(0.55 + 0.45 * grow, max(0.01, grow), 0.55 + 0.45 * grow); s.node.simdOrientation = simd_quatf(angle: m.side * 0.38, axis: V3(0, 1, 0))
        }
        things(m)
    }

    /// Turn the arm so its paw lands on a spot, longer or shorter as needed. He is soft enough for it.
    private func reach(_ i: Int, _ p: V3) {
        let s: Float = i == 0 ? -1 : 1, from = Bram.shoulder * V3(s, 1, 1), a = Bram.paw * V3(s, 1, 1) - from, b = p - from, long = max(0.05, simd_length(b)), by = max(0.8, min(1.6, long / simd_length(a)))
        let arm = joints[i == 0 ? "armL" : "armR"]!, way = simd_normalize(a)
        // Longer along the arm only, so it does not get fatter; the paw keeps its size.
        let along = simd_quatf(from: V3(0, -1, 0), to: way), m = simd_float4x4(simd_quatf(from: way, to: b / long) * along) * simd_float4x4(diagonal: SIMD4(1, by, 1, 1)) * simd_float4x4(along.inverse)
        var place = m; let base = joints["belly"].map { _ in from - rest["belly"]! }!; place.columns.3 = SIMD4(base, 1)
        arm.simdTransform = place
        joints[i == 0 ? "pawL" : "pawR"]!.simdTransform = {
            var keep = simd_float4x4(along) * simd_float4x4(diagonal: SIMD4(1, 1 / by, 1, 1)) * simd_float4x4(along.inverse); keep.columns.3 = SIMD4(a, 1); return keep
        }()
    }

    // MARK: Little habits

    private func fidget(_ m: Moment, _ t: inout Shape, _ e: inout Expression, _ during: (Float, Float, Float) -> Float) {
        let c = m.clock, time = m.time
        if ![.tilt, .clock].contains(m.habit) { t.head = .zero; e.gaze = .zero; if m.seat == 0 { t.yaw *= 0.4 } }
        switch m.habit {
        case .sigh:
            let full = during(0.1, 1.1, 0.5), out = smooth(1.2, 1.9, time) * (1 - smooth(3.3, 4.1, time))
            t.squash = -0.035 * full + 0.05 * out; t.head.x = -0.08 * full + 0.22 * out; t.belly.x = 0.06 * out; t.ears = 0.4 * out
            e.mouth = out > 0.3 && time < 2.7 ? 0.35 : 0; e.lid = out > 0.3 && time < 3 ? 1 : 0
        case .tilt: let on = during(0, 3.9, 0.35); t.head.z = 0.32 * on; t.roll = 0.03 * on; t.ears = -0.2 * on
        case .stare: t.head.x = 0.02; t.yaw = 0; e.gaze = SIMD2(0, 0.25); e.mouth = time > 2.5 && time < 7.6 ? 0.1 : 0; e.wide = time > 7.6 && time < 8.3 ? 1 : 0; t.ears = time > 7.6 && time < 8.3 ? -0.4 : 0.1
        case .shiver:
            // As a wet dog does: once, then again to be sure.
            let on = during(0.7, 2.2, 0.25) + during(3.4, 4.6, 0.25), s = sin(c * 27)
            t.belly = V3(0.12, s * 0.20, 0) * on; t.head = V3(0.10, -s * 0.34, s * 0.10) * on; t.both(simd_mix(Bram.paw, V3(0.262, 0.330, 0.060), V3(repeating: on))); t.out = SIMD2(repeating: 0.12 * on); t.ears = s * 0.6 * on; e.lid = on > 0.4 ? 1 : 0
        case .scratch:
            let on = during(0.1, 5.8, 0.5), s = sin(c * 21) * during(0.7, 5.4, 0.3)
            t.ease(0, V3(0.224 + s * 0.012, 0.640 + s * 0.020, 0.015), on); t.head = V3(0.06, 0.05, 0.20 + s * 0.012) * on; t.belly.z = 0.06 * on; t.step[1] = max(0, s) * 0.020; t.tail = 0.5; e.happy = on > 0.6; e.smile = 0.8
        case .sniff:
            let on = during(0.1, 5.0, 0.5), way = sin(time * 1.5)
            t.head = V3(-0.20 + 0.02 * sin(c * 16), way * 0.42, 0) * on; t.belly.x = 0.07 * on; t.ears = -0.25 * on; e.lid = on > 0.5 && time < 4 ? 1 : 0; e.wide = time > 4.2 && time < 5 ? 1 : 0
            joints["nose"]!.simdScale = V3(repeating: 1 + 0.12 * max(0, sin(c * 16)) * on)
        case .water:
            let on = during(0.1, 6.2, 0.6)
            t.ease(1, V3(0.300, 0.672 + 0.024 * during(1.0, 4.8, 0.6), 0.115), on); t.head = V3(0.05, 0, 0.05) * on; t.belly.z = -0.03 * on; e.gaze = SIMD2(0.5, 1); e.smile = 0.6; e.happy = time > 5
        case .acorn:
            let near = during(3.2, 5.0, 0.5)
            t.both(simd_mix(V3(0.066, 0.392, 0.222), V3(0.062, 0.480, 0.246), V3(repeating: near)) + V3(0, 0.004 * sin(c * 3), 0)); t.head.x = 0.16 - 0.05 * near; e.gaze = SIMD2(0, near > 0.5 ? -0.5 : -1); e.smile = 0.7; e.lid = near > 0.6 ? 1 : 0; e.happy = time > 5.8
        case .clock: t.both(Bram.chest + V3(0.012, -0.030, 0.004)); t.head.z = 0.09; e.smile = 0.6
        case .study:
            // Follows the lines, and turns a page now and then.
            let page = c.truncatingRemainder(dividingBy: 9), turn = smooth(7.6, 8.0, page) * (1 - smooth(8.4, 8.9, page)), line = (c * 0.45).truncatingRemainder(dividingBy: 1)
            t.both(V3(0.118, 0.372, 0.196)); t.ease(1, V3(0.02, 0.440, 0.232), turn); t.head = V3(0.17, (line - 0.5) * 0.10, 0.02); e.gaze = SIMD2(line < 0.33 ? -0.5 : line < 0.66 ? 0 : 0.5, -1)
        case .popcorn:
            // The honey pot under one arm, a pawful every few seconds.
            let bite = time.truncatingRemainder(dividingBy: 4), up = smooth(1.0, 1.6, bite) * (1 - smooth(2.4, 2.9, bite)), dip = smooth(0.2, 0.7, bite) * (1 - up)
            t.put(0, V3(0.108, 0.300, 0.196)); t.put(1, simd_mix(simd_mix(V3(0.150, 0.345, 0.190), V3(0.012, 0.392, 0.214), V3(repeating: dip)), Bram.mouth, V3(repeating: up)))
            t.head = V3(-0.03 + 0.14 * up, 0.12 * m.side, 0.05 * sin(c * 0.6)); e.gaze = SIMD2(0.25, 0.5); e.mouth = bite > 1.5 && bite < 2.1 ? 0.5 : 0; e.happy = bite > 2.1 && bite < 3.4; e.smile = 0.8
        case .listen:
            // Drums along on his belly.
            let on = during(0.1, 10.8, 0.6), beat = c * .pi * 3, a = max(0, sin(beat)), b = max(0, -sin(beat)), sway = sin(beat / 2)
            t.put(0, Bram.tummy + V3(0.014, 0.012 + 0.030 * a, 0.012 + 0.055 * a)); t.put(1, Bram.tummy + V3(0.014, 0.012 + 0.030 * b, 0.012 + 0.055 * b))
            t.roll = sway * 0.05 * on; t.head = V3(0.04, 0, sway * 0.12) * on; t.squash = 0.012 * (a + b); t.tail = 0.5; e.lid = on > 0.6 && time < 9 ? 1 : 0; e.smile = 1
        default: break
        }
    }

    /// Everything he holds is placed after his paws are.
    private func things(_ m: Moment) {
        let doing = m.mode == .habit ? m.habit : nil, c = m.clock, belly = rest["belly"]!, head = rest["head"]!
        for (n, h) in [("book", Habit.study), ("honey", .popcorn), ("acorn", .acorn), ("can", .water)] { want(n, doing == h, m.dt) }
        held["book"]!.node.simdPosition = (paws[0] + V3(-paws[0].x, paws[0].y, paws[0].z)) / 2 * V3(0, 1, 1) + V3(0, 0.040, 0.052) - belly; held["book"]!.node.simdEulerAngles = V3(-0.30, 0, 0)
        held["honey"]!.node.simdPosition = V3(-0.018, 0.330, 0.222) - belly; held["honey"]!.node.simdEulerAngles = V3(0.05, 0, 0.06)
        held["acorn"]!.node.simdPosition = (paws[0] + paws[1]) / 2 + V3(0, 0.030, 0.038) - belly; held["acorn"]!.node.simdEulerAngles = V3(0.1, sin(c * 1.5) * 1.2, 0.18)
        // The can is over his head, so it hangs on it. The paw comes up to meet it.
        let pour = doing == .water ? smooth(1.0, 1.7, m.time) * (1 - smooth(4.8, 5.4, m.time)) : 0
        held["can"]!.node.simdPosition = V3(0.258, 0.756 + 0.044 * pour, 0.150) - head; held["can"]!.node.simdEulerAngles = V3(0, 0.30, 0.42 * pour)
        let spout = held["can"]!.node.simdConvertPosition(V3(-0.134, 0.050, 0), to: joints["head"]!)
        for i in 0..<4 {
            let f = (c * 1.5 + Float(i) / 4).truncatingRemainder(dividingBy: 1), n = held["drop\(i)"]!.node
            n.isHidden = pour < 0.9; n.simdPosition = spout + V3(-0.022 * f, -0.008 - 0.012 * f - 0.070 * f * f, 0)
        }
    }
    override var holding: Int { ["book", "honey", "acorn", "can"].filter { !held[$0]!.node.isHidden }.count }
    /// Where he holds a clock up, in the world.
    override var clockAt: V3 { joints["belly"]!.simdConvertPosition((paws[0] + paws[1]) / 2 + V3(0, 0.022, 0.050) - rest["belly"]!, to: nil) }
}
