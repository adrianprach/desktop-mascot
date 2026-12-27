import SceneKit
import simd

/// A small wooden school chair with a cushion. Its middle is under her hips and it faces the way she does. It is only there while she needs it.
final class Chair {
    let node = SCNNode()
    /// Height of the cushion, in body heights: where her skirt rests when her feet are on the floor.
    static let back: Float = 0.09   // how far her hips and the chair move back as she sits
    static let top: Float = 0.208
    init() {
        let wood = rgb(170, 128, 92), dark = rgb(138, 100, 72), cloth = rgb(150, 62, 70)
        var whole = Mesh()
        func box(_ c: V3, _ r: V3, _ color: V3, lean: Float = 0) {
            // Rounded a little, so the outline stays closed at the corners.
            func corner(_ a: Float) -> Float { powf(powf(abs(cos(a)), 7) + powf(abs(sin(a)), 7), -1 / 7) }
            let e = min(r.y * 0.5, 0.004), rows: [(Float, Float)] = [(-r.y, 0.004), (-r.y + e * 0.25, 0.0012), (-r.y + e, 0), (r.y - e, 0), (r.y - e * 0.25, 0.0012), (r.y, 0.004)]
            whole.add(skinRings(rows.map { y, less in Ring(c: c + V3(0, y, -lean * y), side: V3(1, 0, 0), out: V3(0, 0, 1), w: max(0.001, r.x - less), front: max(0.001, r.z - less), back: max(0.001, r.z - less), color: color) }, segments: 40) { _, a in corner(a) })
        }
        for s in [Float(-1), 1] {
            box(V3(s * 0.098, 0.088, 0.122), V3(0.0085, 0.088, 0.0085), wood)
            box(V3(s * 0.098, 0.088, -0.106), V3(0.0085, 0.088, 0.0085), wood)
            box(V3(s * 0.098, 0.318, -0.122), V3(0.0085, 0.146, 0.0075), wood, lean: 0.11)
            box(V3(s * 0.098, 0.066, 0.008), V3(0.0055, 0.0065, 0.110), dark)
        }
        box(V3(0, 0.066, -0.106), V3(0.094, 0.0065, 0.0055), dark)
        box(V3(0, 0.181, 0.009), V3(0.114, 0.0085, 0.130), wood)
        box(V3(0, Chair.top - 0.009, 0.011), V3(0.100, 0.0090, 0.116), cloth)
        box(V3(0, 0.428, -0.134), V3(0.106, 0.028, 0.0065), wood, lean: 0.11)
        box(V3(0, 0.338, -0.124), V3(0.094, 0.015, 0.0055), wood, lean: 0.11)
        for m in [Body.toon(""), Body.outline("", width: 0.0019)] {
            let g = whole.geometry(origin: .zero, outline: m.cullMode == .front); g.materials = [m]; node.addChildNode(SCNNode(geometry: g))
        }
        node.isHidden = true
    }
    /// `here` runs from gone (0) to standing there (1), `sit` from her standing in front of it to sitting on it.
    func place(here: Float, sit: Float, yaw: Float, size: Float) {
        node.isHidden = here <= 0
        guard here > 0 else { return }
        // It pops up with a little bounce, then slides in under her as she sits.
        let grow = here >= 1 ? 1 : 1 + 2.7 * powf(here - 1, 3) + 1.7 * powf(here - 1, 2)
        let q = simd_quatf(angle: yaw, axis: V3(0, 1, 0))
        node.simdOrientation = q; node.simdScale = V3(repeating: max(0.01, grow) * size)
        node.simdPosition = q.act(V3(0, 0, -0.195 * (1 - sit) - Chair.back * sit)) * size
    }
}
