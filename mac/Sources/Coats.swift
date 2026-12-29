import SceneKit
import simd

/// A thin piece of cloth with two sides: `f` gives its outer face for u and v from 0 to 1.
func leaf(_ cols: Int, _ rows: Int, thick: Float = 0.0035, flip: Bool = false, _ outer: (Float, Float) -> V3, _ inner: V3, _ f: (Float, Float) -> V3) -> Mesh {
    var m = Mesh(); let w = Int32(cols + 1), n = Int32((cols + 1) * (rows + 1))
    var face: [V3] = [], tone: [V3] = []
    for j in 0...rows { for i in 0...cols { let u = Float(i) / Float(cols), v = Float(j) / Float(rows); face.append(f(u, v)); tone.append(outer(u, v)) } }
    func at(_ i: Int, _ j: Int) -> V3 { face[min(max(j, 0), rows) * (cols + 1) + min(max(i, 0), cols)] }
    var away: [V3] = []
    for j in 0...rows { for i in 0...cols { let c = cross(at(i + 1, j) - at(i - 1, j), at(i, j + 1) - at(i, j - 1)); away.append(length(c) > 1e-9 ? normalize(c) : V3(0, 1, 0)) } }
    let sense: Float = flip ? -1 : 1
    m.points = face + zip(face, away).map { $0 - $1 * thick * sense }; m.colors = tone + Array(repeating: inner, count: face.count); m.uvs = Array(repeating: .zero, count: m.points.count)
    for j in 0..<Int32(rows) { for i in 0..<Int32(cols) { let a = j * w + i; m.tris += [a, a + 1, a + w, a + 1, a + w + 1, a + w]; let b = a + n; m.tris += [b, b + w, b + 1, b + 1, b + w, b + w + 1] } }
    func seam(_ e: [Int32]) { for k in 0..<e.count - 1 { let a = e[k], b = e[k + 1]; m.tris += [a, a + n, b, b, a + n, b + n] } }
    let c = Int32(cols), r = Int32(rows)
    seam((0...c).map { $0 }); seam((0...r).map { $0 * w + c }); seam((0...c).map { r * w + c - $0 }); seam((0...r).map { (r - $0) * w })
    if flip { for i in stride(from: 0, to: m.tris.count, by: 3) { m.tris.swapAt(i + 1, i + 2) } }
    return m
}

extension Body {
    static let shirting = rgb(116, 130, 150)   // under a suit
    static let piping = rgb(206, 202, 190), leather = rgb(58, 54, 56), steel = rgb(150, 150, 158)
    static let jacket = rgb(44, 43, 48)   // the blazer under a slipping coat
    var palm: V3 { style.gloves ? rgb(50, 47, 52) : Body.skin }

    /// A coat open below the waist, with a lining, so his legs show between its edges.
    private func openCoat(_ cloth: V3, lining: V3, gap: Float, torn: Float = 0) {
        var out = stack(blouse, color: cloth, steps: 8, segments: style.topPattern.round(180, 480))
        for i in out.points.indices {
            let p = out.points[i], a = atan2(p.x, p.z)
            if torn > 0 { let k = abs(sin(a * 8.5 + 0.8)) * 0.6 + abs(sin(a * 19)) * 0.4; out.points[i].y += torn * k * smooth(0.33, 0.20, p.y) }
        }
        func edge(_ y: Float) -> Float { mix(0.004, gap, smooth(0.535, 0.24, y)) }
        for i in out.points.indices { let p = out.points[i], g = edge(p.y); if p.z > 0 && p.y < 0.54 && abs(abs(p.x) - g) < 0.0030 { out.points[i].x = p.x < 0 ? -g : g } }
        if style.topPattern != .plain { for i in out.points.indices { let p = out.points[i]; out.colors[i] = style.topPattern.on(cloth, atan2(p.x, p.z) * 0.11, p.y) } }
        if style.top == .slipped { for i in out.points.indices where out.points[i].y > 0.648 { out.colors[i] = Body.jacket } }
        if style.top == .officer { for i in out.points.indices where out.points[i].y > 0.2170 && out.points[i].y < 0.2270 { out.colors[i] = Body.piping } }
        func cut(_ p: V3) -> Bool { p.z > 0 && p.y < 0.535 && abs(p.x) < edge(p.y) + 0.0002 || p.y < 0.1965 }
        let all = out.tris; out.tris = []
        for i in stride(from: 0, to: all.count, by: 3) where !(0..<3).allSatisfy({ cut(out.points[Int(all[i + $0])]) }) { out.tris += all[i..<i + 3] }
        var inside = out; inside.tris = []
        for i in stride(from: 0, to: out.tris.count, by: 3) { inside.tris += [out.tris[i], out.tris[i + 2], out.tris[i + 1]] }
        inside.points = inside.points.map { V3($0.x * 0.975, $0.y, $0.z * 0.975) }; inside.colors = inside.colors.map { _ in cloth * 0.74 }
        attach(shaded(out) { p in (1.05 - 0.15 * smooth(0.055, 0.125, abs(p.x))) * drape(p, from: 0.60, to: 0.40, 0.09) }, to: chest, fabric, fabricLine)
        attach(inside, to: chest, inner, nil)
        for s in [Float(-1), 1] { ink([(s * 5, 530), (s * (5 + gap * 330), 420), (s * (3 + gap * 1000), 214)], 0.0016, cloth * 0.5, lift: 0.0016) }
    }
    /// A collar standing round the neck, open in front.
    private func standing(_ cloth: V3, lining: V3, tall: Float, flare: Float, open: Float) {
        thick = true; defer { thick = false }
        attach(leaf(64, 12, thick: 0.004, { _, v in cloth * (0.92 + 0.14 * v) }, lining) { u, v in
            let a = mix(open, 2 * .pi - open, u), back = 0.5 - 0.5 * cos(a), r = mix(0.052, 0.052 + flare, v * v)
            return V3(sin(a) * r, 0.712 + tall * v * (0.72 + 0.28 * back), cos(a) * r * 0.96 - 0.004 - 0.010 * back * v)
        }, to: chest, fabric, fabricLine)
    }
    private func lapels(_ cloth: V3, _ low: Float, _ wide: Float) {
        for s in [Float(-1), 1] {
            patch(flip(s, [(36, 748), (31, 700), (2, low)]), flip(s, [(58, 742), (wide, 684), (12, low - 14)]), 0.0060, cloth)
            ink(flip(s, [(wide - 2, 688), (62, 692), (66, 712)]), 0.0011, cloth * 0.45, lift: 0.0080)
        }
    }
    private func belt(_ y: Float, _ tone: V3, _ metal: V3, tilt: Float = 0, lift: Float = 0.0060) {
        for front in [true, false] { patch([(-140, y + 13 + tilt), (0, y + 10), (140, y + 13 - tilt)], [(-140, y - 8 + tilt), (0, y - 11), (140, y - 8 - tilt)], lift, tone, front: front, border: 1.0, columns: 6) }
        patch([(-12, y + 14), (-12, y - 15)], [(12, y + 14), (12, y - 15)], lift + 0.0026, metal, border: 1.0); patch([(-7, y + 8), (-7, y - 9)], [(7, y + 8), (7, y - 9)], lift + 0.0050, tone * 0.8, border: 0)
    }

    func dressCoat() {
        let cloth = tint.cloth, dark = cloth * 0.5
        switch style.top {
        case .slipped:
            // A blazer over a shirt and loosened tie, and a long coat slipping off his shoulders.
            let jacket = Body.jacket, shirt = rgb(128, 126, 128)
            openCoat(cloth, lining: cloth * 0.55, gap: 0.052, torn: 0.055)
            patch([(-78, 742), (-92, 690), (-84, 600), (-74, 520)], [(78, 742), (92, 690), (84, 600), (74, 520)], 0.0014, jacket, border: 0.8)
            patch([(-36, 748), (-34, 680), (-42, 590), (-46, 512)], [(36, 748), (34, 680), (42, 590), (46, 512)], 0.0036, shirt, border: 1.0)
            ink([(-46, 512), (-18, 494), (0, 518), (18, 494), (46, 512)], 0.0013, lift: 0.0052)
            patch([(-22, 752), (-14, 716), (-1, 700)], [(22, 752), (14, 716), (1, 700)], 0.0052, Body.skin * V3(0.95, 0.91, 0.90), border: 0.6)
            for s in [Float(-1), 1] { patch(flip(s, [(22, 754), (18, 726), (7, 704)]), flip(s, [(42, 746), (44, 712), (28, 692)]), 0.0074, shirt * 1.10) }
            loose = hang(690, 540)
            patch([(-6, 694), (-9, 630), (-13, 572), (-1, 548)], [(8, 694), (11, 630), (15, 572), (3, 548)], 0.0078, rgb(38, 36, 42)); patch([(-10, 712), (-7, 690)], [(12, 712), (9, 690)], 0.0096, rgb(48, 46, 53)); loose = nil
            lapels(jacket * 1.25, 600, 80)
            // The coat's collar, fallen to the middle of his back.
            thick = true
            attach(shaded(strand([V3(-0.082, 0.500, 0.098), V3(-0.098, 0.570, 0.082), V3(-0.114, 0.625, 0.052), V3(-0.120, 0.655, 0.000), V3(-0.092, 0.660, -0.072), V3(0, 0.650, -0.104), V3(0.092, 0.660, -0.072), V3(0.120, 0.655, 0.000), V3(0.114, 0.625, 0.052), V3(0.098, 0.570, 0.082), V3(0.082, 0.500, 0.098)], [(0.008, 0.005), (0.018, 0.008), (0.021, 0.010), (0.024, 0.010), (0.021, 0.010), (0.018, 0.008), (0.008, 0.005)], color: cloth * 1.14, steps: 80, segments: 20) { V3($0.x, 0.02, $0.z) }) { 0.94 + 0.10 * sin($0.x * 90) }, to: chest, fabric, fabricLine)
            thick = false
            for s in [Float(-1), 1] { patch(flip(s, [(76, 392), (78, 372)]), flip(s, [(118, 386), (120, 366)]), 0.0028, cloth * 0.86, border: 0.9) }
        case .officer:
            // Buttoned to the chin, pale edges, a half belt: neat to a fault.
            let trim = Body.piping, silver = rgb(196, 200, 208)
            openCoat(cloth, lining: rgb(92, 108, 128), gap: 0.030)
            patch([(-62, 730), (-66, 660), (-50, 560), (-46, 470)], [(52, 730), (58, 660), (42, 560), (34, 470)], 0.0034, cloth * 1.12, border: 1.0)
            for s in [Float(-1), 1] { ink([(s * 57 - 5, 728), (s * 62 - 4, 660), (s * 46 - 4, 560), (s * 40 - 6, 474)], 0.0018, trim, lift: 0.0062)
                for y in [Float(690), 640, 590, 540] { button(s * 36 - 5, y, 0.0056, silver) } }
            standing(cloth * 1.06, lining: rgb(92, 108, 128), tall: 0.046, flare: -0.002, open: 0.07)
            patch([(-60, 548), (0, 544), (60, 548)], [(-60, 526), (0, 522), (60, 526)], 0.0050, cloth * 0.86, front: false, border: 1.0); seam([(0, 500), (0, 214)], 0.0012, dark)
            for s in [Float(-1), 1] { patch(flip(s, [(64, 456), (66, 434)]), flip(s, [(110, 450), (112, 428)]), 0.0030, cloth * 0.90, border: 0.9) }
        case .caped:
            openCoat(cloth, lining: rgb(98, 34, 44), gap: 0.040, torn: 0.030)
            patch([(-40, 744), (-52, 680), (-46, 600), (-42, 540)], [(40, 744), (52, 680), (46, 600), (42, 540)], 0.0030, rgb(46, 42, 48), border: 1.2)
            for (k, y) in [Float(690), 660, 630, 600].enumerated() { ink([(-44 + Float(k), y), (0, y - 8), (44 - Float(k), y)], 0.0012, rgb(116, 112, 120), lift: 0.0050); button(0, y - 8, 0.0040, Body.steel) }
            for s in [Float(-1), 1] { ink(flip(s, [(52, 736), (58, 680), (50, 600), (44, 540)]), 0.0020, rgb(122, 118, 126), lift: 0.0040) }
            belt(548, Body.leather, Body.steel); belt(508, Body.leather * 0.84, Body.steel * 0.9, tilt: 9)
            patch([(56, 498), (56, 446)], [(98, 494), (98, 442)], 0.0084, Body.leather * 1.15); ink([(57, 478), (76, 472), (97, 474)], 0.0013, lift: 0.0104)
        case .longcoat:
            let shirt = rgb(54, 60, 82)
            openCoat(cloth, lining: rgb(48, 50, 66), gap: 0.062)
            patch([(-38, 748), (-42, 680), (-38, 600), (-38, 506)], [(38, 748), (42, 680), (38, 600), (38, 506)], 0.0030, shirt, border: 1.2)
            ink([(-38, 506), (0, 498), (38, 506)], 0.0013, lift: 0.0048); ink([(0, 690), (1, 600), (0, 506)], 0.0010, shirt * 0.5, lift: 0.0048)
            patch([(-26, 752), (-18, 714), (-1, 676)], [(26, 752), (18, 714), (1, 676)], 0.0046, Body.skin * V3(0.95, 0.91, 0.90), border: 0.6)
            for s in [Float(-1), 1] { patch(flip(s, [(26, 754), (22, 720), (6, 678)]), flip(s, [(44, 744), (46, 706), (26, 672)]), 0.0070, shirt * 1.14) }
            for y in [Float(640), 600, 560, 525] { button(1, y, 0.0036, rgb(150, 146, 140)) }
            lapels(cloth * 1.22, 560, 88); standing(cloth * 1.12, lining: cloth * 0.72, tall: 0.052, flare: 0.016, open: 0.72)
            // A watch chain from lapel to pocket.
            for k in 0..<22 { let t = Float(k) / 21, x = mix(56, 104, t), y = 640 - 80 * sin(t * .pi * 0.62) - 6 * t; let p = on(x * 0.88, (y / 1000 * 1.0 + 0.055 + 0.010) * 1025, 0.0070); attach(ball(p, V3(0.0030, 0.0030, 0.0022), color: Body.steel * 1.2), to: chest, fabric, fabricLine) }
            patch([(-140, 545), (0, 541), (140, 545)], [(-140, 521), (0, 517), (140, 521)], 0.0052, cloth * 0.80, front: false, border: 1.0); patch([(-12, 548), (-12, 514)], [(12, 548), (12, 514)], 0.0076, Body.steel * 0.7, front: false, border: 1.0)
            patch([(-94, 696), (-60, 642), (0, 628)], [(94, 696), (60, 642), (0, 628)], 0.0024, cloth * 0.94, front: false, border: 1.0); seam([(0, 480), (0, 206)], 0.0014, dark)
            for s in [Float(-1), 1] { patch(flip(s, [(76, 446), (78, 424)]), flip(s, [(122, 440), (124, 418)]), 0.0030, cloth * 0.88, border: 0.9) }
        default: break
        }
    }
    /// A suit jacket worn open over a shirt, a tie and a belt. The tie takes the accessory colour.
    func dressSuit() {
        let cloth = tint.cloth, dark = cloth * 0.45, print = style.topPattern, shirt = Body.shirting, tie = tint.extra * 0.84, horn = rgb(30, 28, 32)
        /// The jacket's edges, falling away from each other below the belt, where it is cut open.
        func edge(_ y: Float) -> Float { 0.0484 + 0.0207 * powf(max(0, 0.55 - y) / 0.15, 2.2) }
        shell(cloth, under: 0.560, gap: edge)
        patch([(-34, 750), (-48, 690), (-50, 630), (-49, 572)], [(34, 750), (48, 690), (50, 630), (49, 572)], 0.0014, shirt, border: 0)
        for s in [Float(-1), 1] { ink(flip(s, [(24, 660), (30, 630), (28, 600)]), 0.0010, shirt * 0.72, lift: 0.0026) }
        patch([(-49, 584), (0, 581), (49, 584)], [(-49, 563), (0, 560), (49, 563)], 0.0030, rgb(34, 31, 34), border: 0.8)
        patch([(-12, 586), (-12, 558)], [(12, 586), (12, 558)], 0.0052, Body.steel * 1.15, border: 0.8); patch([(-7, 580), (-7, 564)], [(7, 580), (7, 564)], 0.0074, rgb(34, 31, 34), border: 0)
        // Collar buttoned up to the knot.
        attach(stack([(0.712, 0.046, 0.046, 0.050), (0.728, 0.038, 0.040, 0.044), (0.740, 0.034, 0.036, 0.040), (0.7415, 0.029, 0.030, 0.035)], color: shirt * 1.05, segments: 48), to: chest, plain, line)
        for s in [Float(-1), 1] { patch(flip(s, [(20, 757), (12, 738), (8, 718)]), flip(s, [(37, 752), (40, 724), (30, 694)]), 0.0085, shirt * 1.08, border: 1.2) }
        loose = hang(700, 574)
        patch([(-7, 704), (-13, 650), (-18, 604), (-1, 580)], [(7, 704), (13, 650), (18, 604), (1, 580)], 0.0090, tie, border: 1.2)
        ink([(-5, 690), (-2, 664), (-5, 636)], 0.0010, tie * 0.6, lift: 0.0112); loose = nil
        patch([(-14, 730), (-8, 700)], [(14, 730), (8, 700)], 0.0112, tie * 1.12, border: 1.2)
        for s in [Float(-1), 1] {
            // Lapel, collar and the notch between them, then the edge falling away to the hem.
            patch(flip(s, [(42, 728), (49, 690), (51, 650), (49, 606)]), flip(s, [(74, 716), (86, 694), (76, 652), (51, 602)]), 0.0056, cloth * 1.16, border: 1.2, print: print)
            patch(flip(s, [(30, 757), (35, 738), (43, 714)]), flip(s, [(48, 752), (62, 736), (70, 712)]), 0.0072, cloth * 1.10, border: 1.1)
            ink(flip(s, [Float(606), 550, 510, 470, 435, 403].map { (edge($0 / 1000) / 0.000987 + 1, $0) }), 0.0017, lift: 0.0026)
            patch(flip(s, [(76, 566), (78, 540)]), flip(s, [(118, 560), (118, 534)]), 0.0026, cloth * 1.06, border: 0.9)
            ink(flip(s, [(80, 650), (76, 600), (80, 540)]), 0.0009, dark); ink(flip(s, [(58, 596), (72, 586), (90, 590)]), 0.0009, dark)
            ink(flip(s, [(58, 690), (52, 600), (62, 500), (66, 404)]), 0.0009, dark, front: false)
        }
        patch([(64, 662), (65, 651)], [(95, 669), (96, 658)], 0.0030, cloth * 1.22, border: 0.9)
        for y in [Float(600), 556] { button(-57, y, 0.0048, horn); ink([(55, y), (66, y - 1)], 0.0010, dark) }
        // Down the back to a single vent.
        ink([(0, 706), (0, 560), (0, 470)], 0.0011, dark, front: false); ink([(0, 470), (1, 440), (3, 403)], 0.0020, front: false)
        ink([(-50, 650), (-24, 636), (0, 640), (26, 634), (52, 648)], 0.0010, dark, front: false); ink([(-44, 560), (-10, 552), (40, 558)], 0.0010, dark, front: false)
    }
    /// A seam down the back, drawn with the lining, so it goes when the cloth folds up on a chair.
    private func seam(_ l: Line, _ w: Float, _ color: V3) {
        onLining = true; ink(l, w, color, front: false); onLining = false
    }
    func finishCoat(_ s: Float, _ wrist: V3, _ a: SCNNode, _ b: SCNNode, _ at: (Float) -> V3) {
        func ring(_ c: V3, _ r: (Float, Float), _ size: (Float, Float), _ tone: V3, _ n: SCNNode) {
            attach(strand((0...20).map { let q = Float($0) / 20 * 2 * .pi; return c + V3(cos(q) * r.0, 0.10 * s * cos(q) * r.0, sin(q) * r.1) }, [size, size], color: tone, steps: 48, segments: 14) { $0 - c }, to: n, plain, line)
        }
        switch style.top {
        case .slipped: ring(at(0.40), (0.0315, 0.0350), (0.0120, 0.0066), tint.cloth * 1.14, a); ring(wrist + V3(0, 0.020, 0), (0.0255, 0.0285), (0.0130, 0.0040), tint.cloth * 0.92, b)
        case .officer: ring(wrist + V3(0, 0.026, 0), (0.0248, 0.0276), (0.0022, 0.0016), Body.piping, b)
        case .longcoat: ring(wrist + V3(0, 0.030, 0), (0.0258, 0.0286), (0.0056, 0.0030), tint.cloth * 0.80, b)
        case .suit:
            // A line of shirt under the sleeve, buttons along its seam, and a watch on his left.
            var cuff = stack([(0.443, 0.0185, 0.0205, 0.0205), (0.444, 0.0222, 0.0250, 0.0250), (0.458, 0.0226, 0.0254, 0.0254), (0.460, 0.018, 0.020, 0.020)], x: wrist.x, z: wrist.z, color: Body.shirting * 1.08)
            for i in cuff.points.indices where cuff.points[i].y < 0.4435 { cuff.colors[i] = Body.ink }   // dark inside
            attach(cuff, to: b, plain, line)
            for y in [Float(0.462), 0.471, 0.480] { attach(ball(V3(wrist.x + s * 0.0190, y, wrist.z - 0.0205), V3(0.0030, 0.0030, 0.0030), color: rgb(30, 28, 32)), to: b, plain, fine) }
            if s > 0 {
                // On the hand, not the sleeve, so it stays round his wrist when that bends.
                let hand = hand[1], own = Body.toon(""), edge = Body.outline("", width: 0.0013), c = wrist + V3(0, -0.031, 0), face = wrist + V3(0.0196, -0.0325, 0)
                attach(strand((0...20).map { let q = Float($0) / 20 * 2 * .pi; return c + V3(cos(q) * 0.0184, 0.0018 * cos(q), sin(q) * 0.0178) }, [(0.0050, 0.0018), (0.0050, 0.0018)], color: Body.steel, steps: 48, segments: 14) { $0 - c }, to: hand, own, edge)
                attach(ball(face, V3(0.0036, 0.0096, 0.0080), color: Body.steel * 0.8), to: hand, own, edge); attach(ball(face + V3(0.0014, 0, 0), V3(0.0030, 0.0072, 0.0060), color: rgb(232, 230, 222)), to: hand, own, nil)
            }
        case .caped:
            // Bracers, and layered plates on both shoulders.
            attach(stack([(0.462, 0.0215, 0.0245, 0.0245), (0.466, 0.0250, 0.0285, 0.0285), (0.530, 0.0305, 0.0340, 0.0340), (0.536, 0.0270, 0.0300, 0.0300)], x: wrist.x - s * 0.004, z: wrist.z - 0.003, color: Body.leather, segments: 40), to: b, plain, line)
            for y in [Float(0.482), 0.506] { ring(V3(wrist.x - s * 0.004, y, wrist.z - 0.003), (0.0270 + (y - 0.482) * 0.10, 0.0305 + (y - 0.482) * 0.10), (0.0034, 0.0020), Body.leather * 1.5, b) }
        default: break
        }
    }
    /// Tall boots with laces or straps, over trousers (`wide` 1) or a bare leg.
    func bootShaft(_ s: Float, _ x: Float, _ shin: SCNNode, _ wide: Float) {
        guard style.shoes == .laced || style.shoes == .strapped else { return }
        func sized(_ m: Mesh) -> Mesh { var m = m; if wide != 1 { m.points = m.points.map { V3(x + ($0.x - x) * wide, $0.y, -0.004 + ($0.z + 0.004) * wide) } }; return m }
        let laced = style.shoes == .laced, top: Float = laced ? 0.128 : 0.182, c = tint.shoe
        attach(sized(shaded(stack([(0.040, 0.0330, 0.0370, 0.0360), (0.070, 0.0375, 0.0415, 0.0420), (top - 0.012, 0.0385, 0.0425, 0.0435), (top, 0.0400, 0.0440, 0.0450), (top + 0.001, 0.0330, 0.0370, 0.0380)], x: x, z: -0.004, color: c, segments: 44)) { 1.06 - 0.16 * smooth(0.010, 0.036, abs($0.x - x)) }), to: shin, plain, line)
        if laced { for k in 0..<4 { let y = 0.062 + Float(k) * 0.015; crease([V3(x - 0.013, y, 0.0365), V3(x, y + 0.004, 0.0400), V3(x + 0.013, y, 0.0365)].map { V3(x + ($0.x - x) * wide, $0.y, -0.004 + ($0.z + 0.004) * wide) }, 0.0016, rgb(172, 150, 118), to: shin) { _ in V3(0, 0, 1) } } }
        else { for y in [Float(0.084), 0.122, 0.160] { attach(sized(strand((0...20).map { let q = Float($0) / 20 * 2 * .pi; return V3(x + cos(q) * 0.0368, y, -0.004 + sin(q) * 0.0410) }, [(0.0050, 0.0026), (0.0050, 0.0026)], color: c * 0.72, steps: 48, segments: 12) { V3($0.x - x, 0, $0.z) }), to: shin, plain, line); attach(sized(ball(V3(x + s * 0.0385, y, 0.004), V3(0.0030, 0.0062, 0.0062), color: Body.steel)), to: shin, plain, line) } }
    }

    /// Dark lenses in her glasses, or his.
    func lenses() {
            for s in [Float(-1), 1] {
                var m = Mesh(); func seat(_ x: Float, _ y: Float) -> V3 { V3(x, y, 0.1006 - (abs(x) - 0.018) * 0.52) }
                m.points = [seat(s * 0.043, 0.8500)] + (0..<40).map { let a = Float($0) / 40 * 2 * .pi; return seat(s * 0.043 + sin(a) * 0.0250, 0.8500 + cos(a) * 0.0215) }
                m.colors = m.points.map { simd_mix(rgb(44, 34, 36), rgb(116, 78, 60), V3(repeating: smooth(0.860, 0.828, $0.y))) }; m.uvs = Array(repeating: .zero, count: 41)
                for k in 0..<Int32(40) { m.tris += [0, 1 + (k + 1) % 40, 1 + k] }
                attach(m, to: head, plain, nil)
                crease([seat(s * 0.043 - 0.012, 0.8590) + V3(0, 0, 0.001), seat(s * 0.043 - 0.006, 0.8620) + V3(0, 0, 0.001), seat(s * 0.043 + 0.002, 0.8625) + V3(0, 0, 0.001)], 0.0012, rgb(214, 196, 184), to: head) { _ in V3(0, 0, 1) }
            }
    }
    func buildCape() {
        guard style.top == .caped else { return }
        let own = Body.toon(""), edge = Body.outline("")
        let cape = SCNNode(); joint(cape, V3(0, 0.700, -0.030), chest); cape.name = "cape"; joint(fall, V3(0, 0.700, -0.030), cape)
        let cloth = rgb(48, 46, 52), red = rgb(116, 34, 46)
        attach(leaf(110, 60, thick: 0.005, flip: true, { u, v in simd_mix(cloth, rgb(92, 34, 42), V3(repeating: 0.75 * smooth(0.80, 1.0, v))) * (1 + 0.10 * sin(u * 44)) }, red) { u, v in
            let a = mix(0.42 * .pi, 1.58 * .pi, u), side = abs(u - 0.5) * 2, r = mix(0.082, 0.205, powf(v, 0.75)) * (1 + 0.045 * v * sin(u * 44))
            let tear = (abs(sin(u * 23 + 0.6)) * 0.6 + abs(sin(u * 51)) * 0.4) * 0.075 * smooth(0.78, 1, v)
            return V3(sin(a) * r * (1 + 0.10 * v), 0.712 - v * (0.545 - 0.040 * side) + tear, cos(a) * r * 0.82 - 0.010 - 0.030 * v)
        }, to: fall, own, edge)
        // A short mantle over the shoulders, pinned in front.
        attach(leaf(110, 26, thick: 0.005, flip: true, { u, v in cloth * (1.12 + 0.08 * sin(u * 60)) }, red) { u, v in
            let a = mix(0.16 * .pi, 1.84 * .pi, u), wide = 0.5 - 0.5 * cos(2 * a), tear = (abs(sin(u * 31)) * 0.6 + abs(sin(u * 67)) * 0.4) * 0.024 * smooth(0.7, 1, v)
            return V3(sin(a) * mix(0.050, 0.152, powf(v, 0.62)), 0.735 - 0.095 * v * v - 0.012 * v + 0.004 * wide + tear, cos(a) * mix(0.050, 0.104, powf(v, 0.62)) - 0.006)
        }, to: cape, own, edge)
        attach(leaf(64, 12, thick: 0.004, { _, v in cloth * (1.05 + 0.2 * v) }, red) { u, v in
            let a = mix(0.62, 2 * .pi - 0.62, u), back = 0.5 - 0.5 * cos(a), r = mix(0.050, 0.082, v * v)
            return V3(sin(a) * r, 0.728 + 0.066 * v * (0.75 + 0.25 * back), cos(a) * r * 0.96 - 0.006 - 0.012 * back * v)
        }, to: cape, own, edge)
        for s in [Float(-1), 1] {
            for (k, d) in [Float(0), 0.024, 0.046].enumerated() {
                var m = ball(.zero, V3(0.047 - Float(k) * 0.003, 0.021, 0.056 - Float(k) * 0.004), color: k == 1 ? rgb(84, 82, 90) : rgb(98, 96, 106)); let lean = simd_quatf(angle: -s * (0.42 + 0.20 * Float(k)), axis: V3(0, 0, 1))
                m.points = m.points.map { lean.act($0) + V3(s * (0.116 + d * 0.62), 0.700 - d, 0) }; attach(m, to: cape, own, edge)
            }
            attach(ball(V3(s * 0.040, 0.690, 0.070), V3(0.010, 0.010, 0.006), color: Body.steel), to: cape, own, edge)
        }
        attach(strand([V3(-0.040, 0.690, 0.074), V3(0, 0.672, 0.090), V3(0.040, 0.690, 0.074)], [(0.0026, 0.0026), (0.0026, 0.0026)], color: Body.steel, steps: 24, segments: 10) { _ in V3(0, 0, 1) }, to: cape, own, edge)
        cape.simdPosition.y += 0.034
    }
    /// Extra locks over a short cut.
    func looseEnds() {
        let c = Body.skull
        if style.hair == .tousled || style.hair == .spiky {
            // Untidy ends lifting off the outline.
            let up: Float = style.hair == .spiky ? 0.020 : 0.006
            for i in 0..<13 {
                let a = Float(i) / 13 * 2 * .pi + 0.3, u = Float((i * 5) % 7) / 7, x = sin(a), z = cos(a), y = 0.900 + 0.062 * u
                lock([V3(x * 0.040, 0.990, c.z + z * 0.040), V3(x * 0.092, 0.975 + 0.006 * u, c.z + z * 0.086), V3(x * 0.120, mix(y, 0.965, 0.45), c.z + z * 0.110), V3(x * (0.140 + 0.012 * u), y + up, c.z + z * (0.128 + 0.010 * u))], [(0.008, 0.005), (0.015, 0.008), (0.011, 0.007), (0.0005, 0.0005)], dark: i % 3 == 0 ? 0.25 : 0)
            }
            for (x, y, h) in [(Float(-0.03), Float(1.018), Float(0.046)), (0.026, 1.014, 0.040), (0.0, 1.022, -0.03)] { lock([V3(x * 0.4, 0.992, c.z), V3(x, 1.006, c.z + 0.012), V3(x + h * 0.5, y, c.z + 0.004), V3(x + h, y + up * 0.8, c.z - 0.016)], [(0.008, 0.005), (0.013, 0.007), (0.009, 0.006), (0.0005, 0.0005)]) }
        }
        if style.hair == .shoulderTail {
            // Long at the front, and a thin tail over one shoulder.
            for s in [Float(-1), 1] { lock([V3(s * 0.062, 0.958, 0.030), V3(s * 0.100, 0.915, 0.046), V3(s * 0.101, 0.865, 0.042), V3(s * 0.094, s < 0 ? 0.792 : 0.812, 0.050)], [(0.008, 0.005), (0.016, 0.009), (0.013, 0.008), (0.0005, 0.0005)], dark: 0.1) }
            attach(ball(V3(0.050, 0.826, -0.084), V3(0.013, 0.010, 0.013), color: rgb(60, 84, 108)), to: head, plain, line)
            for (d, w) in [(Float(0), Float(0.013)), (0.010, 0.010), (-0.009, 0.010)] { lock([V3(0.048, 0.832, -0.086), V3(0.090 + d, 0.800, -0.070), V3(0.122 + d, 0.745, 0.010), V3(0.108 + d, 0.690, 0.086), V3(0.098 + d, 0.600 + d * 2, 0.104)], [(0.008, 0.007), (w, 0.010), (w * 1.1, 0.010), (w * 0.9, 0.008), (0.0005, 0.0005)], dark: d == 0 ? 0 : 0.15) }
        }
    }
    /// Combed flat from the hairline over the top to the back of his head, with two strands that got away.
    func slickedBack() {
        let c = Body.skull
        /// `across` is the angle out from the middle, `over` runs from the face (0) over the top to the back (pi).
        func at(_ across: Float, _ over: Float, _ lift: Float) -> V3 {
            let z = cos(over); return V3(sin(across) * (0.109 + lift), c.y + cos(across) * sin(over) * (skullHeight + lift), c.z + cos(across) * z * ((z > 0 ? skullFront : skullBack) + lift))
        }
        for i in 0..<15 {
            let k = Float(i) / 14 * 2 - 1, a = k * 1.12, u = Float((i * 5) % 7) / 7
            // From where the hair starts at this point of the forehead.
            var t0: Float = 0.2; while t0 < 1.4 { let p = at(a, t0, 0); if p.y > hairline(p) + 0.002 { break }; t0 += 0.01 }
            let end: Float = .pi + 0.02 + 0.10 * u + 0.18 * smooth(1.0, 0.4, abs(a))
            lock((0...8).map { let f = Float($0) / 8, t = mix(t0, end, f); return at(a * (1 - 0.10 * f), t, 0.002 + 0.011 * smooth(0, 0.22, f) * (1 - 0.65 * smooth(0.55, 0.9, f)) + 0.002 * u - 0.022 * smooth(0.90, 1, f)) },
                 [(0.0075, 0.0028), (0.0130, 0.0044), (0.0145, 0.0046), (0.0145, 0.0046), (0.0140, 0.0046), (0.0120, 0.0046), (0.0005, 0.0005)], dark: [0, 0.30, 0.12][i % 3], blunt: true)
        }
        for s in [Float(-1), 1] {
            // The sides, straight back over the ears.
            for (y, z, d) in [(Float(0.936), Float(0.052), Float(0)), (0.915, 0.044, 0.25), (0.894, 0.036, 0.10)] {
                lock([V3(s * (0.094 + (0.936 - y) * 0.10), y, z), V3(s * 0.110, y - 0.002, z - 0.040), V3(s * 0.112, y - 0.012, -0.046), V3(s * 0.086, y - 0.026, -0.088), V3(s * 0.050, y - 0.040, -0.098)], [(0.0050, 0.0030), (0.0125, 0.0056), (0.0130, 0.0060), (0.0115, 0.0055), (0.0005, 0.0005)], dark: d, blunt: true)
            }
            lock([V3(s * 0.099, 0.905, 0.030), V3(s * 0.097, 0.880, 0.026), V3(s * 0.090, 0.848, 0.022)], [(0.010, 0.005), (0.009, 0.005), (0.0005, 0.0005)])   // a sideburn
        }
        curtain(17, bottom: 0.826, reach: (0.101, 0.074), jag: 0.012, wide: 0.019, around: 1.10, seed: 3, flat: 0.92)
        for (x, y, out) in [(Float(-0.030), Float(0.880), Float(0.016)), (-0.017, 0.900, 0.012)] {
            func front(_ x: Float, _ y: Float, _ lift: Float) -> V3 { let u = x / 0.109, v = (y - c.y) / skullHeight; return V3(x, y, c.z + skullFront * sqrt(max(0.05, 1 - u * u - v * v)) + lift) }
            lock([front(-0.010, 0.958, 0.006), front(mix(-0.010, x, 0.55), 0.944, out), front(x * 1.05, mix(0.944, y, 0.55), out), front(x, y, 0.006)], [(0.003, 0.003), (0.0058, 0.0042), (0.0045, 0.0035), (0.0005, 0.0005)])
        }
    }
    /// Swept up from the hairline and back, with a pale streak and two strands that will not stay.
    func sweptUp() {
        let c = Body.skull
            func front(_ x: Float, _ y: Float, _ lift: Float) -> V3 { let u = x / 0.109, v = (y - c.y) / skullHeight; return V3(x, y, c.z + skullFront * sqrt(max(0.05, 1 - u * u - v * v)) + lift) }
            for i in 0..<17 {
                let t = Float(i) / 16 - 0.5, side = abs(t) * 2, x = t * 0.180, u = Float((i * 5) % 7) / 7; streak = i == 11 || i == 12
                lock([front(x * 0.96, 0.917 - 0.034 * side * side - 0.008 * u, 0.001), front(x * 1.02 + 0.003, 0.946 - 0.024 * side * side, 0.014 + 0.005 * u), V3(x * 1.05 + 0.006, c.y + skullHeight + 0.006 + 0.008 * u - 0.044 * side * side, c.z + 0.042), V3(x * 1.05 + 0.008, c.y + skullHeight + 0.002 - 0.050 * side * side, c.z - 0.036), V3(x * 0.92, 0.940 - 0.03 * side + 0.012 * u, c.z - skullBack * 0.95)], [(0.0012, 0.002), (0.0095, 0.008), (0.0125, 0.009), (0.0115, 0.008), (0.0005, 0.0005)], dark: i % 2 == 0 ? 0 : 0.30)
            }
            streak = false
            for (a, b, y) in [(Float(-0.020), Float(-0.052), Float(0.872)), (-0.012, -0.026, 0.884)] { lock([front(a, 0.950, 0.012), front(mix(a, b, 0.4), 0.932, 0.026), front(mix(a, b, 0.8), 0.905, 0.022), front(b, y, 0.012)], [(0.003, 0.003), (0.0075, 0.005), (0.0055, 0.004), (0.0005, 0.0005)]) }
    }
}
