import SceneKit
import simd

/// Smooth bends. Instead of one stiff drawing per joint, cloth and skin become one surface whose points follow the two joints nearest to them.
/// Everything is bound in the pose she is assembled in, so standing straight she looks exactly as modelled.
extension Body {
    /// Extra joints that carry no parts of their own. They share out a bend or a twist so the surface keeps its thickness.
    struct Helpers {
        let armHalf = SCNNode(), arm = [SCNNode(), SCNNode(), SCNNode()]      // half the lift, then none, a third and two thirds of the twist
        let elbowHalf = SCNNode(), fore = [SCNNode(), SCNNode(), SCNNode()]
        let kneeHalf = SCNNode()
    }
    static func part(_ q: simd_quatf, _ t: Float) -> simd_quatf { simd_slerp(Stance.still, q.real < 0 ? simd_quatf(vector: -q.vector) : q, t) }

    func addHelpers() {
        for i in 0..<2 {
            let h = Helpers()
            for n in [h.armHalf] + h.arm { n.simdPosition = upperArm[i].simdPosition; collar[i].addChildNode(n) }
            for n in [h.elbowHalf] + h.fore { n.simdPosition = foreArm[i].simdPosition; upperArm[i].addChildNode(n) }
            h.kneeHalf.simdPosition = shin[i].simdPosition; thigh[i].addChildNode(h.kneeHalf)
            helpers.append(h)
        }
    }

    /// Put every joint where a moment says. Characters without the extra joints get the same turns folded into the ones they have.
    func hold(_ s: Stance, grounded: Bool) {
        root.simdPosition = s.place; root.simdOrientation = s.turn; hips.simdOrientation = s.hips
        for (k, group) in [upperArm, foreArm, hand, thigh, shin, foot].enumerated() { for i in 0..<2 { group[i].simdOrientation = s.limbs[k * 2 + i] } }
        guard look.supple else {
            chest.simdOrientation = s.waist * s.chest; head.simdOrientation = s.neck * s.head
            for i in 0..<2 { upperArm[i].simdPosition = shoulders[i] + s.collar[i].act(Stance.collarbone[i]) - Stance.collarbone[i] }
            return
        }
        waist.simdOrientation = s.waist; chest.simdOrientation = s.chest; neck.simdOrientation = s.neck; head.simdOrientation = s.head
        for i in 0..<2 {
            let h = helpers[i], upper = s.collar[i].inverse * s.limbs[i], lower = s.limbs[2 + i]
            func untwist(_ k: Int, _ much: Float) -> simd_quatf { simd_quatf(angle: -(much == 1 ? s.twist[k] : s.wound[k] * much), axis: V3(0, 1, 0)) }
            collar[i].simdOrientation = s.collar[i]; upperArm[i].simdOrientation = upper
            for k in 0..<3 {
                let left = 1 - Float(k) / 3
                h.arm[k].simdOrientation = upper * untwist(i, left); h.fore[k].simdOrientation = lower * untwist(2 + i, left)
            }
            h.armHalf.simdOrientation = Body.part(upper * untwist(i, 1), 0.5)
            h.elbowHalf.simdOrientation = Body.part(lower * untwist(2 + i, 1), 0.5)
            h.kneeHalf.simdOrientation = Body.part(s.limbs[8 + i], 0.5)
            // On tiptoe the toes stay flat on the floor.
            let w = foot[i].simdWorldTransform, ahead = simd_normalize(V3(w.columns.2.x, w.columns.2.y, w.columns.2.z)), ball = w * SIMD4(toe[i].simdPosition, 1)
            let down = max(0, min(0.7, asin(max(-1, min(1, -ahead.y))))) * (grounded ? 1 - smooth(0.030, 0.065, ball.y) : 0)
            toe[i].simdOrientation = simd_slerp(toe[i].simdOrientation, simd_quatf(angle: -down, axis: V3(1, 0, 0)), 0.3)   // eased, so they never snap
        }
    }

    /// `even` spreads a bend evenly, which keeps the inside of a deep one from pinching.
    /// Joints along a line, each with the place where it has full hold. Between two of them a point follows both.
    private typealias Chain = [(joint: SCNNode, at: Float)]
    private func along(_ c: Chain, _ x: Float, even: Bool = false) -> [(SCNNode, Float)] {
        guard x > c[0].at else { return [(c[0].joint, 1)] }
        for k in 1..<c.count where x < c[k].at { let t = even ? (x - c[k - 1].at) / (c[k].at - c[k - 1].at) : smooth(c[k - 1].at, c[k].at, x); return [(c[k - 1].joint, 1 - t), (c[k].joint, t)] }
        return [(c[c.count - 1].joint, 1)]
    }
    /// Which joints move a point, given the part it belongs to. `p` is where it is when she is assembled.
    private func hold(_ p: V3, of node: SCNNode, _ at: (SCNNode) -> V3) -> [(SCNNode, Float)] {
        let i = p.x < 0 ? 0 : 1, h = helpers[i]
        if node === upperArm[i] || node === foreArm[i] {
            let s = at(upperArm[i]).y, e = s - at(foreArm[i]).y, w = s - at(hand[i]).y
            return along([(collar[i], -0.022), (h.armHalf, -0.002), (h.arm[0], 0.020), (h.arm[1], 0.042), (h.arm[2], 0.063), (upperArm[i], e - 0.031),
                          (h.elbowHalf, e), (h.fore[0], e + 0.031), (h.fore[1], e + 0.053), (h.fore[2], e + 0.070), (foreArm[i], w - 0.008)], s - p.y, even: true)
        }
        if node === thigh[i] || node === shin[i] {
            let k = at(shin[i]).y, a = k - at(foot[i]).y
            return along([(thigh[i], -0.034), (h.kneeHalf, 0), (shin[i], 0.034), (shin[i], a - 0.022), (foot[i], a + 0.012)], k - p.y, even: true)
        }
        if node === foot[i] { return along([(foot[i], -0.014), (toe[i], 0.014)], p.z - at(toe[i]).z) }
        guard node === chest else { return [(node, 1)] }
        var w = along([(hips, at(waist).y - 0.020), (waist, at(waist).y + 0.025), (chest, at(chest).y + 0.030)], p.y)
        // Up the middle to the neck, and out over the shoulders to the arms.
        let n = smooth(0.050, 0.030, abs(p.x)) * smooth(at(neck).y - 0.006, at(neck).y + 0.026, p.y)
        let c = smooth(0.018, 0.050, abs(p.x)) * smooth(0.672, 0.712, p.y), a = 0.5 * smooth(0.044, 0.074, abs(p.x)) * smooth(0.680, 0.722, p.y)
        if n > 0 || c > 0 {
            w = [(chest, (1 - n) * (1 - c)), (neck, n), (collar[i], (1 - n) * c * (1 - a)), (h.armHalf, (1 - n) * c * a)]
            let low = 1 - smooth(at(chest).y, at(chest).y + 0.030, p.y)
            if low > 0 { w = w.map { ($0.0, $0.1 * (1 - low)) } + [(waist, low)]; w.sort { $0.1 > $1.1 }; w = Array(w.prefix(4)) }
        }
        return w
    }

    /// One surface for each of the given materials.
    func bind(_ materials: [SCNMaterial]) {
        func placed(_ n: SCNNode) -> simd_float4x4 { n === root ? matrix_identity_float4x4 : placed(n.parent!) * n.simdTransform }
        var where_: [ObjectIdentifier: V3] = [:]
        func at(_ n: SCNNode) -> V3 {
            if let p = where_[ObjectIdentifier(n)] { return p }
            let m = placed(n).columns.3; let p = V3(m.x, m.y, m.z); where_[ObjectIdentifier(n)] = p; return p
        }
        let bones = [hips, lining, waist, chest, neck, head] + collar + upperArm + foreArm + thigh + shin + foot + toe + helpers.flatMap { [$0.armHalf, $0.elbowHalf, $0.kneeHalf] + $0.arm + $0.fore }
        var number: [ObjectIdentifier: UInt16] = [:]
        for (k, b) in bones.enumerated() { number[ObjectIdentifier(b)] = UInt16(k) }
        let inverse = bones.map { NSValue(scnMatrix4: SCNMatrix4(placed($0).inverse)) }
        for m in materials {
            var whole = Mesh(), weights: [Float] = [], indices: [UInt16] = []
            for p in parts where p.material === m {
                let start = whole.points.count
                whole.add(p.mesh.moved(from: rest[ObjectIdentifier(p.node)]!, scale: p.node.simdScale, to: at(p.node)))
                for q in whole.points[start...] {
                    var w = hold(q, of: p.node, at).filter { $0.1 > 0.0005 }
                    let sum = w.reduce(0) { $0 + $1.1 }
                    while w.count < 4 { w.append((p.node, 0)) }
                    for (n, x) in w { weights.append(x / sum); indices.append(number[ObjectIdentifier(n)]!) }
                }
            }
            guard !whole.points.isEmpty else { continue }
            parts.removeAll { $0.material === m }
            let g = whole.geometry(origin: .zero, outline: m.cullMode == .front), n = whole.points.count
            g.materials = [m]
            let w = SCNGeometrySource(data: weights.withUnsafeBufferPointer { Data(buffer: $0) }, semantic: .boneWeights, vectorCount: n, usesFloatComponents: true, componentsPerVector: 4, bytesPerComponent: 4, dataOffset: 0, dataStride: 16)
            let k = SCNGeometrySource(data: indices.withUnsafeBufferPointer { Data(buffer: $0) }, semantic: .boneIndices, vectorCount: n, usesFloatComponents: false, componentsPerVector: 4, bytesPerComponent: 2, dataOffset: 0, dataStride: 8)
            let node = SCNNode(geometry: g), skin = SCNSkinner(baseGeometry: g, bones: bones, boneInverseBindTransforms: inverse, boneWeights: w, boneIndices: k)
            skin.skeleton = root
            node.skinner = skin
            node.boundingBox = (SCNVector3(-1.5, -1, -1.5), SCNVector3(1.5, 2, 1.5))   // never culled while she stretches
            root.addChildNode(node)
        }
    }
}
