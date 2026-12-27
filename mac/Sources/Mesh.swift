import SceneKit
import simd

typealias V3 = SIMD3<Float>
func rgb(_ r: Float, _ g: Float, _ b: Float) -> V3 { V3(r, g, b) / 255 }
func mix(_ a: Float, _ b: Float, _ t: Float) -> Float { a + (b - a) * t }
func smooth(_ a: Float, _ b: Float, _ x: Float) -> Float { let t = min(1, max(0, (x - a) / (b - a))); return t * t * (3 - 2 * t) }

/// Triangles with a colour at every point. Lengths are in body heights, Y up, facing +Z.
struct Mesh {
    var points: [V3] = [], colors: [V3] = [], uvs: [SIMD2<Float>] = [], tris: [Int32] = []
    var ink: [Float] = []            // line weight at each point; empty means full
    private var settled: [V3] = []   // normals of parts already joined

    mutating func add(_ other: Mesh) {
        // Each part keeps its own normals, so touching parts do not smooth into each other.
        settled += other.normals()
        if ink.count < points.count { ink += Array(repeating: 1, count: points.count - ink.count) }
        ink += other.ink.isEmpty ? Array(repeating: 1, count: other.points.count) : other.ink
        let base = Int32(points.count)
        points += other.points; colors += other.colors; uvs += other.uvs
        tris += other.tris.map { $0 + base }
    }
    /// Normals averaged at shared positions, so outlines stay closed.
    func normals() -> [V3] {
        if !settled.isEmpty { return settled }
        var sums: [SIMD3<Int32>: V3] = [:]
        func key(_ p: V3) -> SIMD3<Int32> { SIMD3<Int32>(Int32((p.x * 20000).rounded()), Int32((p.y * 20000).rounded()), Int32((p.z * 20000).rounded())) }
        for i in stride(from: 0, to: tris.count, by: 3) {
            let a = points[Int(tris[i])], b = points[Int(tris[i + 1])], c = points[Int(tris[i + 2])]
            let n = cross(b - a, c - a)
            for p in [a, b, c] { sums[key(p), default: .zero] += n }
        }
        return points.map { let n = sums[key($0)] ?? V3(0, 1, 0); return length(n) > 1e-12 ? normalize(n) : V3(0, 1, 0) }
    }
    func geometry(origin: V3, outline: Bool = false) -> SCNGeometry {
        let n = normals()
        func source(_ values: [V3], _ semantic: SCNGeometrySource.Semantic) -> SCNGeometrySource {
            let data = values.flatMap { [$0.x, $0.y, $0.z] }.withUnsafeBufferPointer { Data(buffer: $0) }
            return SCNGeometrySource(data: data, semantic: semantic, vectorCount: values.count, usesFloatComponents: true, componentsPerVector: 3, bytesPerComponent: 4, dataOffset: 0, dataStride: 12)
        }
        let uv = SCNGeometrySource(textureCoordinates: outline ? points.indices.map { CGPoint(x: ink.isEmpty ? 1 : CGFloat(ink[$0]), y: CGFloat(uvs[$0].y)) } : uvs.map { CGPoint(x: CGFloat($0.x), y: CGFloat($0.y)) })
        // Vertex colours are read as linear light.
        let linear = colors.map { c in V3(powf(c.x, 2.2), powf(c.y, 2.2), powf(c.z, 2.2)) }
        return SCNGeometry(sources: [source(points.map { $0 - origin }, .vertex), source(n, .normal), source(linear, .color), uv],
                           elements: [SCNGeometryElement(indices: tris, primitiveType: .triangles)])
    }
    /// The same piece moved from its modelled place to where its joint puts it.
    func moved(from: V3, scale: V3, to: V3) -> Mesh {
        var m = self
        m.settled = normals().map { simd_normalize($0 / scale) }
        m.points = points.map { ($0 - from) * scale + to }
        if scale != V3(1, 1, 1) { m.ink = (ink.isEmpty ? Array(repeating: 1, count: points.count) : ink).map { $0 * (scale.x + scale.y + scale.z) / 3 } }   // small parts keep fine outlines
        return m
    }
    /// Turn triangles outward.
    mutating func faceOut() {
        var volume: Float = 0
        for i in stride(from: 0, to: tris.count, by: 3) {
            volume += dot(points[Int(tris[i])], cross(points[Int(tris[i + 1])], points[Int(tris[i + 2])]))
        }
        if volume < 0 { for i in stride(from: 0, to: tris.count, by: 3) { tris.swapAt(i + 1, i + 2) } }
    }
}

extension Mesh {
    /// Marks how a piece swings: for hair, the number of the spring that moves it; for a tie, how freely each point hangs.
    func swinging(_ how: (V3) -> Float) -> Mesh {
        var m = self
        for i in m.points.indices { m.uvs[i].y = how(m.points[i]) }
        return m
    }
}

/// One cross-section: half-width along `side`, half-depths along `out` in front and behind.
struct Ring { var c: V3, side: V3, out: V3, w: Float, front: Float, back: Float, color: V3 }

func skinRings(_ rings: [Ring], segments: Int = 28, shape: (Int, Float) -> Float = { _, _ in 1 }) -> Mesh {
    var m = Mesh()
    func put(_ p: V3, _ c: V3) { m.points.append(p); m.colors.append(c); m.uvs.append(SIMD2(0, 0)) }
    put(rings[0].c, rings[0].color)
    for (i, r) in rings.enumerated() {
        for k in 0..<segments {
            let a = Float(k) / Float(segments) * 2 * .pi
            let s = shape(i, a)
            put(r.c + r.side * cos(a) * r.w * s + r.out * sin(a) * (sin(a) > 0 ? r.front : r.back) * s, r.color)
        }
    }
    put(rings[rings.count - 1].c, rings[rings.count - 1].color)
    let n = Int32(segments), last = Int32(m.points.count - 1)
    for k in 0..<n { m.tris += [0, 1 + (k + 1) % n, 1 + k] }
    for i in 0..<Int32(rings.count - 1) {
        for k in 0..<n {
            let a = 1 + i * n + k, b = 1 + i * n + (k + 1) % n
            m.tris += [a, b, a + n, b, b + n, a + n]
        }
    }
    for k in 0..<n { m.tris += [last, last - n + k, last - n + (k + 1) % n] }
    m.faceOut()
    return m
}

func curve(_ p: [V3], _ t: Float) -> V3 {
    let x = min(max(t, 0), 1) * Float(p.count - 1)
    let i = min(Int(x), p.count - 2), f = x - Float(i)
    let a = p[max(0, i - 1)], b = p[i], c = p[i + 1], d = p[min(p.count - 1, i + 2)]
    let f2 = f * f, f3 = f2 * f
    let q0 = 2 * b, q1 = (c - a) * f, q2 = (2 * a - 5 * b + 4 * c - d) * f2, q3 = (3 * b - a - 3 * c + d) * f3
    return (q0 + q1 + q2 + q3) * 0.5
}
func curve(_ v: [Float], _ t: Float) -> Float { curve(v.map { V3($0, 0, 0) }, t).x }

/// Upright solid from (height, half-width, front depth, back depth).
func stack(_ rows: [(Float, Float, Float, Float)], x: Float = 0, z: Float = 0, color: V3, steps: Int = 5, segments: Int = 28) -> Mesh {
    var rings: [Ring] = []
    let count = (rows.count - 1) * steps
    for i in 0...count {
        let t = Float(i) / Float(count)
        rings.append(Ring(c: V3(x, curve(rows.map { $0.0 }, t), z), side: V3(1, 0, 0), out: V3(0, 0, 1),
                          w: max(0.0003, curve(rows.map { $0.1 }, t)), front: max(0.0003, curve(rows.map { $0.2 }, t)), back: max(0.0003, curve(rows.map { $0.3 }, t)), color: color))
    }
    return skinRings(rings, segments: segments)
}

/// A limb, strand or ribbon along a curve. `sizes` are (half-width, half-thickness); `out` says which way its flat side faces.
func strand(_ path: [V3], _ sizes: [(Float, Float)], color: V3, tip: V3? = nil, steps: Int = 18, segments: Int = 12, tapered: Bool = false, out: (V3) -> V3) -> Mesh {
    var rings: [Ring] = []
    for i in 0...steps {
        let t = Float(i) / Float(steps)
        let p = curve(path, t)
        let d = normalize(curve(path, min(1, t + 0.02)) - curve(path, max(0, t - 0.02)))
        var o = out(p); o = normalize(o - d * dot(o, d))
        let w = max(0.0004, curve(sizes.map { $0.0 }, t)), h = max(0.0004, curve(sizes.map { $0.1 }, t))
        rings.append(Ring(c: p, side: normalize(cross(d, o)), out: o, w: w, front: h, back: h, color: tip.map { color + ($0 - color) * t * t } ?? color))
    }
    var m = skinRings(rings, segments: segments)
    if tapered {
        // Lines swell from nothing at the root and thin out to a point at the tip.
        let weights = (0...steps).map { i -> Float in
            let t = Float(i) / Float(steps)
            return smooth(0.02, 0.22, t) * min(1, max(0.12, rings[i].w / 0.009))
        }
        m.ink = [0] + weights.flatMap { Array(repeating: $0, count: segments) } + [0]
    }
    return m
}
func ball(_ c: V3, _ r: V3, color: V3) -> Mesh {
    var rings: [Ring] = []
    for i in 0...12 {
        let a = Float(i) / 12 * .pi
        let s = max(0.01, sin(a))
        rings.append(Ring(c: c + V3(0, -cos(a) * r.y, 0), side: V3(1, 0, 0), out: V3(0, 0, 1), w: r.x * s, front: r.z * s, back: r.z * s, color: color))
    }
    return skinRings(rings, segments: 20)
}
