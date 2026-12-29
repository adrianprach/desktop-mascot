import simd

/// Hair for all five. Original's is traced from the smooth photo, the others from the character sheet.
extension Body {
    static let skull = V3(0, 0.875, -0.008)
    /// Depth and height of the hair on top of the head. The sheet's hair stands further off the forehead and sits flatter behind.
    var skullFront: Float { style.hair == .original ? 0.108 : 0.119 }
    var skullBack: Float { style.hair == .original ? 0.121 : 0.108 }
    var skullHeight: Float { style.hair == .original ? 0.122 : 0.130 }
    var hairOut: (V3) -> V3 { { p in V3(p.x, max(0, p.y - 0.90) * 1.2, p.z + 0.008) } }

    func buildHair() {
        buildCap()
        if !style.hair.designed || style.tie != .original { buildSalon(); coat = []; return }
        switch style.hair {
        case .original: longMessy()
        case .blazer: shag()
        case .buns: spaceBuns()
        case .bob: choppyBob()
        case .ponytail: sidePonytail()
        default: break
        }
        coat = []
    }

    // MARK: Pieces

    /// Where the hair starts, from the forehead (turn 0) over the ear down to the nape.
    func hairline(_ p: V3) -> Float {
        let turn = abs(atan2(p.x, p.z)), high: Float = style.hair == .slicked ? 0.012 * smooth(0, 0.55, turn) * smooth(1.10, 0.80, turn) : 0   // higher at the temples
        return 0.925 + high - 0.058 * smooth(0.95, 1.35, turn) - 0.056 * smooth(1.97, 2.08, turn) - (style.hair.cropped ? 0.016 : 0.030) * smooth(2.10, 2.75, turn)
    }
    private func buildCap() {
        let c = Body.skull, front = skullFront
        // Skull cap, open at the face.
        var rings: [Ring] = []
        let tied = style.gathered, neat = style.hair != .original || tied || style.fringe == .back, count = neat ? 120 : 40   // combed close to the head at the back
        for i in 0...count {
            let a = Float(i) / Float(count) * .pi, s = max(0.004, sin(a))
            rings.append(Ring(c: c + V3(0, -cos(a) * skullHeight, 0), side: V3(1, 0, 0), out: V3(0, 0, 1), w: 0.109 * s, front: front * s, back: skullBack * s, color: tint.hair))
        }
        var cap = skinRings(rings, segments: neat ? 240 : 96)
        func open(_ p: V3) -> Bool { neat ? p.y < hairline(p) : p.y < 0.79 || (p.z > 0.058 && p.y < 0.925) || (p.z > -0.034 && p.y < (p.z > 0.006 ? 0.872 : 0.858)) }
        let all = cap.tris
        cap.tris = []
        for i in stride(from: 0, to: all.count, by: 3) {
            let corners: [Int32] = [all[i], all[i + 1], all[i + 2]]
            let gone = corners.allSatisfy { open(cap.points[Int($0)]) }
            if !gone { cap.tris += corners }
        }
        if neat { for i in cap.points.indices where open(cap.points[i]) { cap.points[i].y = hairline(cap.points[i]) } }   // a clean edge
        if tied || style.hair.cropped {
            for i in cap.points.indices {
                let p = cap.points[i]
                // Combed up from the nape, so the back of the head tucks in, with the underside in shade.
                if p.z < 0 { cap.points[i].z = p.z * (1 - (style.hair == .original ? 0.40 : style.hair.cropped && !tied ? 0.46 : 0.66) * smooth(0.872, 0.785, p.y)) }
                cap.colors[i] += (tint.hairDark - cap.colors[i]) * 0.42 * smooth(0.870, 0.852, p.y)
            }
        }
        if style.hair == .ponytail { for i in cap.points.indices { cap.colors[i] += (rgb(92, 82, 72) - cap.colors[i]) * smooth(0.972, 0.994, cap.points[i].y + abs(cap.points[i].x) * -0.10) * 0.8 } }   // grown-out roots
        // The crown narrows into the side hair without a step.
        cap.points = cap.points.map { V3($0.x * (1 - 0.17 * smooth(0.96, 0.87, $0.y)), $0.y, $0.z) }
        coat.append(cap)
        attach(cap, to: head, hairMaterial, hairLine)
    }
    /// Hair is drawn a little narrower below the crown.
    private func narrow(_ y: Float) -> Float { 1 - 0.17 * smooth(0.96, 0.87, y) }
    /// Which spring in Swing.hair moves a lock, from where its tip hangs.
    private func group(_ tip: V3) -> Int {
        if let swings { return swings }
        if style.hair == .ponytail && tip.x > 0.10 && tip.z < -0.06 { return 7 }
        if tip.y > 0.83 && tip.z > 0.03 { return 1 }
        if tip.z > -0.01 { return tip.x < 0 ? 2 : 3 }
        return abs(tip.x) < 0.045 ? 5 : tip.x < 0 ? 4 : 6
    }
    func lock(_ path: [V3], _ sizes: [(Float, Float)], dark: Float = 0, blunt: Bool = false) {
        // Loose ends on top go under a hat.
        if style.headwear.covers && path.last!.y > 0.955 { return }
        let base = streak ? rgb(196, 196, 204) : tint.hair + (tint.hairDark - tint.hair) * dark
        // Longer hair falls closer to the body.
        var path = path.map { V3($0.x * (1 - 0.17 * smooth(0.96, 0.87, $0.y)), $0.y, $0.z) }, sizes = sizes
        if texture.0 > 0 {
            // Waves grow on the way down. Neighbours start at different points.
            let start = path[0].x * 90 + path.last!.x * 40 + path.last!.z * 25, from = path, widths = sizes, n = 22
            path = (0...n).map { let t = Float($0) / Float(n), p = curve(from, t), fall = smooth(0.93, 0.80, p.y), a = (from[0].y - p.y) * 2 * .pi * texture.1 / 0.30 + start; return p + V3(sin(a), 0, 0.7 * cos(a)) * texture.0 * fall }
            sizes = (0...n).map { let t = Float($0) / Float(n); return (max(0.0005, curve(widths.map { $0.0 }, t)), max(0.0005, curve(widths.map { $0.1 }, t))) }
        }
        let group = Float(self.group(path.last!))
        let m = strand(path, sizes, color: base, tip: base + (tint.light - tint.hair) * 0.42, steps: texture.0 > 0 ? 64 : 48, segments: 28, tapered: !blunt, out: hairOut).swinging { _ in group }
        coat.append(m)
        attach(m, to: head, hairMaterial, hairLine)
    }
    private func onSkull(_ x: Float, _ y: Float, _ lift: Float) -> V3 {
        let c = Body.skull, u = x / 0.109, v = (y - c.y) / skullHeight
        return V3(x, y, c.z + skullFront * sqrt(max(0.10, 1 - u * u - v * v)) + lift)
    }
    /// A point on the front of the hair in thousandths of the photo's height: x from the middle, y from the floor.
    private func traced(_ x: Float, _ y: Float, _ lift: Float) -> V3 {
        let v = 0.789 + (y - 826) / 820
        return onSkull(x / 820 / narrow(v), v, lift)
    }
    /// Fringe locks: root to tip, then width and lift.
    private func bangs(_ fringe: [([(Float, Float)], Float, Float)], clear: Float = 0, blunt: Bool = false) {
    for f in fringe {
        lock([traced(f.0[0].0, f.0[0].1, -0.014), traced(f.0[1].0, f.0[1].1, f.2 * 0.6 + clear * 0.6), traced(f.0[2].0, f.0[2].1, 0.002 + f.2 + clear * 0.5), traced(f.0[3].0, f.0[3].1, 0.003 + f.2 * 0.5 + clear)],
             [(0.008, 0.004), (f.1 * 0.95, 0.007), (f.1 * 0.8, 0.007), blunt ? (f.1 * 0.72, 0.004) : (0.0005, 0.0005)], blunt: blunt)
    }
    }
    private func showBrows() {
        // Her brows show through the fringe, as drawn.
        for s in [Float(-1), 1] {
            attach(strand([traced(s * 18, 908, 0.018), traced(s * 29, 910, 0.018), traced(s * 40, 909.5, 0.0165), traced(s * 51, 907, 0.0125)], [(0.0004, 0.0004), (0.0013, 0.0005), (0.0011, 0.0005), (0.0003, 0.0003)], color: tint.hairDark * 0.62, steps: 20, segments: 8, out: hairOut), to: head, hairMaterial, nil)
        }
    }
    enum View { case front, back, left, right }
    /// Pen strokes on the hair. Each point is dropped onto the hair from the side it is seen from.
    func stroke(_ points: [(Float, Float)], _ width: Float, _ color: V3, from view: View = .front) {
        /// Turned so the viewer looks along z, and turned back.
        func seen(_ p: V3) -> V3 { switch view { case .front: p; case .back: V3(p.x, p.y, -p.z); case .right: V3(p.z, p.y, p.x); case .left: V3(p.z, p.y, -p.x) } }
        func placed(_ p: V3) -> V3 { switch view { case .front: p; case .back: V3(p.x, p.y, -p.z); case .right: V3(p.z, p.y, p.x); case .left: V3(-p.z, p.y, p.x) } }
        let path = points.map { V3($0.0 / 820, 0.789 + ($0.1 - 826) / 820, 0) }, n = 9
        var spots = (0...n).map { curve(path, Float($0) / Float(n)) }
        var low = spots[0], high = spots[0]
        for p in spots { low = simd_min(low, p); high = simd_max(high, p) }
        var depth = [Float](repeating: -1, count: n + 1), under = [Float](repeating: 0, count: n + 1)   // and which spring moves the lock there
        for m in coat {
            for i in stride(from: 0, to: m.tris.count, by: 3) {
                let a = seen(m.points[Int(m.tris[i])]), b = seen(m.points[Int(m.tris[i + 1])]), c = seen(m.points[Int(m.tris[i + 2])])
                if min(a.x, b.x, c.x) > high.x || max(a.x, b.x, c.x) < low.x || min(a.y, b.y, c.y) > high.y || max(a.y, b.y, c.y) < low.y { continue }
                let area = (b.x - a.x) * (c.y - a.y) - (c.x - a.x) * (b.y - a.y)
                if abs(area) < 1e-12 { continue }
                for k in 0...n {
                    let p = spots[k]
                    let u = ((p.x - a.x) * (c.y - a.y) - (c.x - a.x) * (p.y - a.y)) / area, v = ((b.x - a.x) * (p.y - a.y) - (p.x - a.x) * (b.y - a.y)) / area
                    if u >= 0 && v >= 0 && u + v <= 1 {
                        let z = a.z + (b.z - a.z) * u + (c.z - a.z) * v
                        if z > depth[k] { depth[k] = z; under[k] = m.uvs[Int(m.tris[i])].y }
                    }
                }
            }
        }
        if depth.contains(where: { $0 < 0 }) { return }   // off the edge of the hair
        for k in 0...n { spots[k].z = max(depth[k], ((k > 0 ? depth[k - 1] : depth[k]) + (k < n ? depth[k + 1] : depth[k])) / 2) + 0.0005 }
        attach(strand(spots.map(placed), [(0.0002, 0.0003), (width, 0.0005), (width * 0.9, 0.0005), (0.0002, 0.0003)], color: color, steps: 20, segments: 6, out: view == .front ? hairOut : { V3($0.x, 0, $0.z) }).swinging { p in under[(0...n).min { simd_distance_squared(placed(spots[$0]), p) < simd_distance_squared(placed(spots[$1]), p) }!] }, to: head, hairMaterial, nil)
    }
    func hairs(_ list: [([V3], Float)]) {
        for (path, w) in list {
            let path = path.map { V3($0.x * narrow($0.y), $0.y, $0.z) }
            attach(strand(path, [(0.0004, 0.0004), (w, w), (w * 0.8, w * 0.8), (0.0003, 0.0003)], color: tint.hairDark, steps: 28, segments: 8, out: hairOut).swinging { [g = Float(group(path.last!))] _ in g }, to: head, hairMaterial, nil)
        }
    }
    func flecks() {
        let light = tint.light
        // Flecks of light around the crown and down the front locks: middle, length, lean, width.
        for (x, y, long, lean, w) in [
            (-77, 953, 9, -3, 1.2), (-74, 951, 10, -3, 1.3), (-71, 950, 7, -2, 1.0), (-64.5, 948, 13, -4, 1.3), (-61.5, 951, 12, -3, 1.5), (-58.5, 950, 8, -2, 1.1), (-49.5, 945, 2.5, 0, 0.9),
            (-14.5, 943.5, 12, 4, 1.4), (-10.5, 944.5, 6, 2, 1.0), (-3.5, 941.5, 9, 4, 1.2), (25.5, 944.5, 8, 3, 1.4), (45, 947.5, 3, 0, 0.9),
            (50, 951, 9, 3, 1.1), (52.5, 951.5, 14, 4, 1.6), (56, 948.5, 10, 4, 1.4), (66, 953, 8, 3, 1.2), (69.5, 952, 13, 4, 1.5), (73, 948, 9, 4, 1.2),
            (-70, 833, 10, 0, 1.1), (-67.5, 829, 14, 0, 1.3), (-65, 826, 8, 0, 1.0), (63, 840, 9, 0, 1.0), (65.5, 836, 14, 0, 1.3), (68, 831, 9, 0, 1.0)] as [(Float, Float, Float, Float, Float)] {
            if abs(x) > 60 && (y > 900 || style.hair != .original) { continue }   // those would smear round the side
            stroke([(x - lean / 2, y + long / 2), (x, y), (x + lean / 2, y - long / 2)], w / 850, light)
        }
        if style.hair == .original { return }
        for view in [View.right, .left] {
            for (x, y, long) in [(Float(4), Float(940), Float(10)), (-2, 938, 15), (-8, 941, 9), (-52, 938, 12), (-58, 936, 16), (-64, 933, 9)] { mark([(x + 1, y + long / 2), (x, y), (x - 3, y - long / 2)], 0.0015, light, from: view) }
        }
    }

    /// The fringe each of the five was drawn with.
    func ownFringe() {
        switch style.hair {
        case .original:
        let fringe: [([(Float, Float)], Float, Float)] = [
            ([(-40, 972), (-74, 936), (-84, 905), (-90, 866)], 0.016, 0.000),
            ([(-34, 974), (-62, 938), (-69, 902), (-62, 862)], 0.018, 0.003),
            ([(-30, 975), (-52, 940), (-57, 912), (-56, 884)], 0.011, 0.005),
            ([(-26, 976), (-37, 946), (-39, 916), (-29, 887)], 0.0085, 0.006),
            ([(-22, 977), (-27, 948), (-25, 915), (-8, 884)], 0.0100, 0.008),
            ([(14, 976), (52, 948), (78, 912), (88, 872)], 0.021, 0.000),
            ([(4, 977), (36, 950), (68, 919), (88, 883)], 0.019, 0.003),
            ([(-6, 978), (13, 951), (38, 922.5), (76, 886)], 0.0170, 0.006),
            ([(-14, 978), (-10, 947), (11, 916), (53, 888)], 0.0148, 0.008)]
            bangs(fringe)
            showBrows()
        case .blazer:
        sheetBangs([
            ([(-30, 972), (-72, 935), (-92, 895), (-98, 838)], 0.018, 0.000), ([(30, 972), (76, 935), (94, 895), (98, 838)], 0.018, 0.000),
            ([(-26, 974), (-62, 940), (-72, 900), (-68, 852)], 0.015, 0.003), ([(26, 974), (66, 940), (75, 900), (70, 852)], 0.015, 0.003),
            ([(-22, 975), (-46, 948), (-54, 915), (-56, 878)], 0.010, 0.006),
            ([(-12, 977), (-20, 950), (-21, 922), (-28, 892)], 0.011, 0.008), ([(-4, 978), (-2, 950), (-3, 920), (-8, 888)], 0.011, 0.006),
            ([(4, 978), (14, 950), (17, 918), (12, 884)], 0.011, 0.008), ([(12, 977), (32, 950), (36, 918), (30, 880)], 0.011, 0.006), ([(20, 976), (50, 945), (55, 912), (48, 880)], 0.011, 0.004)])
        case .bob:
        sheetBangs([
            ([(-30, 972), (-74, 935), (-92, 895), (-94, 835)], 0.018, 0.000), ([(30, 972), (76, 935), (94, 895), (96, 835)], 0.018, 0.000),
            ([(-26, 974), (-60, 940), (-71, 900), (-66, 848)], 0.015, 0.003), ([(24, 975), (58, 945), (70, 902), (68, 850)], 0.015, 0.003),
            ([(-20, 975), (-42, 948), (-50, 910), (-56, 872)], 0.009, 0.006), ([(-14, 977), (-22, 948), (-22, 905), (-14, 866)], 0.012, 0.007),
            ([(-6, 978), (0, 948), (6, 900), (16, 842)], 0.013, 0.009), ([(4, 978), (24, 950), (32, 905), (34, 860)], 0.013, 0.006), ([(14, 977), (44, 948), (54, 905), (54, 862)], 0.012, 0.004)])
        case .buns:
        sheetBangs([
            ([(-30, 972), (-70, 935), (-86, 895), (-86, 846)], 0.016, 0.000), ([(30, 972), (72, 935), (86, 895), (86, 846)], 0.016, 0.000),
            ([(-26, 974), (-58, 940), (-67, 900), (-60, 850)], 0.014, 0.003), ([(-12, 977), (-18, 948), (-14, 900), (-4, 848)], 0.014, 0.008),
            ([(-2, 978), (8, 948), (14, 905), (24, 860)], 0.013, 0.006), ([(8, 978), (30, 948), (40, 910), (46, 870)], 0.012, 0.004), ([(18, 976), (52, 945), (64, 905), (66, 858)], 0.014, 0.002)])
        case .ponytail:
        sheetBangs([
            ([(-30, 972), (-76, 935), (-92, 892), (-98, 836)], 0.017, 0.000), ([(30, 972), (72, 935), (86, 895), (84, 846)], 0.015, 0.000),
            ([(-26, 974), (-62, 940), (-73, 900), (-70, 848)], 0.014, 0.003), ([(-16, 977), (-30, 948), (-36, 905), (-42, 866)], 0.010, 0.006),
            ([(-8, 978), (-4, 948), (0, 900), (12, 840)], 0.014, 0.009), ([(4, 978), (22, 948), (34, 905), (40, 864)], 0.013, 0.006), ([(14, 977), (44, 948), (60, 900), (70, 854)], 0.014, 0.004)])
        default: break
        }
    }
    func cutFringe(_ list: [([(Float, Float)], Float, Float)], blunt: Bool = false) { bangs(list.map { ($0.0.map(fit), $0.1, $0.2) }, clear: style.hair == .original ? 0.002 : 0.013, blunt: blunt) }
    /// Below a half-up tie, the cut's own lengths.
    func designedLengths() {
        switch style.hair {
        case .blazer: shagLengths()
        case .bob: bobLengths()
        default: longLengths()
        }
    }

    // MARK: Original

    private func longMessy() {
        fringe()
        longLengths()
        // Loose single hairs, lifting away from the outline.
        for (path, w) in [
            ([V3(-0.098, 0.918, 0.022), V3(-0.122, 0.890, 0.024), V3(-0.133, 0.846, 0.024), V3(-0.133, 0.800, 0.022)], 0.0017),
            ([V3(-0.112, 0.850, 0.000), V3(-0.119, 0.790, 0.006), V3(-0.123, 0.740, 0.004), V3(-0.114, 0.700, 0.000)], 0.0018),
            ([V3(0.112, 0.856, 0.000), V3(0.119, 0.795, 0.006), V3(0.124, 0.745, 0.004), V3(0.118, 0.700, 0.000)], 0.0018),
            ([V3(0.116, 0.800, -0.040), V3(0.138, 0.730, -0.046), V3(0.140, 0.670, -0.052), V3(0.154, 0.620, -0.060)], 0.0016),
            ([V3(-0.020, 0.900, -0.128), V3(-0.030, 0.820, -0.142), V3(-0.052, 0.750, -0.140), V3(-0.074, 0.690, -0.138)], 0.0015)] as [([V3], Float)] {
            attach(strand(path, [(0.0004, 0.0004), (w, w), (w * 0.8, w * 0.8), (0.0003, 0.0003)], color: tint.hairDark, steps: 28, segments: 8, out: hairOut).swinging { [g = Float(group(path.last!))] _ in g }, to: head, hairMaterial, nil)
        }
        let pen = tint.hairDark * 0.60
        for (points, w) in [
            ([(-5, 971), (3, 945), (14, 927), (26, 910)], 0.0011), ([(39, 975), (51, 966), (65, 945), (73, 921), (73, 904)], 0.0014),
            ([(33, 942), (39, 926), (47, 911)], 0.0012), ([(11, 937), (18, 921), (29, 907)], 0.0010), ([(54, 934), (61, 921), (68, 908)], 0.0009),
            ([(-58, 962), (-69, 941), (-74, 916)], 0.0011), ([(-49, 938), (-51, 921), (-48, 904)], 0.0011), ([(-22, 995), (-33, 993.5), (-41, 994)], 0.0010),
            ([(66, 880), (70, 840), (70, 792)], 0.0010), ([(57, 862), (60, 812), (56, 762)], 0.0009),
            ([(-65, 876), (-71, 838), (-72, 790)], 0.0010), ([(-56, 858), (-60, 808), (-55, 760)], 0.0009)] as [([(Float, Float)], Float)] { stroke(points, w, pen) }
        stroke([(-24, 979), (-19, 985), (-12, 989)], 0.0022, tint.hairDark)
        flecks()
        if style.tufts { tufts() }
    }
    /// Her double cowlick.
    func tufts() {
        // Loose tufts on her right, flicking up and back.
        lock([V3(-0.026, 0.974, 0.020), V3(-0.066, 0.974, 0.016), V3(-0.094, 0.990, 0.006), V3(-0.104, 1.026, -0.006)], [(0.010, 0.006), (0.014, 0.007), (0.009, 0.006), (0.0005, 0.0005)])
        lock([V3(-0.050, 0.958, 0.016), V3(-0.092, 0.945, 0.018), V3(-0.118, 0.946, 0.008), V3(-0.146, 0.962, -0.004)], [(0.010, 0.006), (0.013, 0.007), (0.008, 0.005), (0.0005, 0.0005)])
    }

    private func longLengths() {
        for s in [Float(-1), 1] {
            // Before the ear: overlapping waves that hang in front of her shoulders. The cheek stays clear from the side.
            let w: Float = s < 0 ? 0 : 0.006   // the two sides are not mirror images
            lock([V3(s * 0.064, 0.956, 0.022), V3(s * 0.100, 0.910, 0.032), V3(s * 0.099, 0.845, 0.024), V3(s * 0.106, 0.775, 0.036), V3(s * 0.105, 0.735, 0.054), V3(s * 0.097, 0.702, 0.070), V3(s * 0.085, 0.667 + w, 0.078)],
                 [(0.008, 0.005), (0.017, 0.009), (0.015, 0.010), (0.018, 0.011), (0.016, 0.010), (0.010, 0.008), (0.0005, 0.0005)], dark: 0.35)
            lock([V3(s * 0.062, 0.958, 0.030), V3(s * 0.097, 0.912, 0.040), V3(s * 0.095, 0.845, 0.032), V3(s * 0.094, 0.775, 0.050), V3(s * 0.090, 0.732, 0.072), V3(s * 0.077, 0.694, 0.086), V3(s * 0.058, 0.661 - w * 0.5, 0.093)],
                 [(0.008, 0.005), (0.016, 0.009), (0.013, 0.009), (0.015, 0.010), (0.014, 0.010), (0.009, 0.007), (0.0005, 0.0005)])
            lock([V3(s * 0.092, 0.850, 0.034), V3(s * 0.082, 0.780, 0.058), V3(s * 0.073, 0.727, 0.080), V3(s * 0.055, 0.681 + w, 0.090)],
                 [(0.006, 0.005), (0.008, 0.007), (0.006, 0.006), (0.0005, 0.0005)], dark: 0.15)
            lock([V3(s * 0.062, 0.955, 0.034), V3(s * 0.090, 0.915, 0.058), V3(s * 0.093, 0.880, 0.060), V3(s * 0.094, 0.838, 0.046)], [(0.008, 0.005), (0.015, 0.008), (0.012, 0.007), (0.0005, 0.0005)], dark: 0.1)
            // Behind the ear: a full wave over the shoulder, ending in two flicks.
            lock([V3(s * 0.090, 0.925, -0.036), V3(s * 0.106, 0.860, -0.044), V3(s * 0.114, 0.785, -0.032), V3(s * 0.119, 0.710, -0.036), V3(s * 0.128, 0.640, -0.044), V3(s * 0.126, 0.590, -0.052), V3(s * 0.134, 0.545 + w, -0.056)],
                 [(0.010, 0.006), (0.020, 0.010), (0.024, 0.012), (0.026, 0.013), (0.022, 0.012), (0.014, 0.009), (0.0005, 0.0005)], dark: 0.06)
            lock([V3(s * 0.106, 0.850, -0.050), V3(s * 0.119, 0.775, -0.036), V3(s * 0.129, 0.690, -0.038), V3(s * 0.148, 0.640, -0.040), V3(s * 0.172, 0.590 - w, -0.044)],
                 [(0.008, 0.006), (0.014, 0.009), (0.015, 0.009), (0.011, 0.007), (0.0005, 0.0005)])
        }
        // Back hair parts at the nape and falls over each shoulder, leaving the collar in view.
        for s in [Float(-1), 1] {
            for layer in 0..<2 {
                let count = layer == 0 ? 5 : 7
                for i in 0..<count {
                    let u = Float(i) / Float(count - 1), a = 0.10 + u * 1.17
                    let k: Float = layer == 0 ? 0.93 : 1
                    let jag = Float((i * 5 + layer * 3 + (s > 0 ? 2 : 0)) % 7) / 7 - 0.5
                    let sx = s * sin(a) * k, sz = -cos(a) * k
                    let nape = V3(s * (0.040 + 0.079 * u), 0.762 - 0.012 * u, -0.104 + 0.080 * u)
                    let fall = V3(s * (0.096 + 0.044 * u), 0.672 - 0.020 * u + jag * 0.01, -0.112 + 0.098 * u)
                    let tip = V3(s * (0.122 + 0.036 * u + jag * 0.030), 0.590 - 0.030 * (1 - abs(2 * u - 1)) + jag * 0.045, -0.122 + 0.118 * u + jag * 0.012)
                    // The dark lining stays well inside the outer locks.
                    let tuck = layer == 0 ? V3(-s * 0.010, 0.012, 0.020) : .zero
                    lock([V3(sx * 0.050, 0.964, sz * 0.055 - 0.008), V3(sx * 0.099, 0.916, sz * 0.110 - 0.008), V3(sx * 0.116, 0.840, sz * 0.120 - 0.006), nape + tuck, fall + tuck, tip + tuck],
                         [(0.008, 0.005), (0.026, 0.009), (0.030, 0.012), (0.024, 0.011), (0.018, 0.010), (0.0005, 0.0005)], dark: layer == 0 ? 0.9 : max(0, jag) * 0.3)
                }
            }
        }
    }

    // MARK: From the sheet

    // The sheet draws bigger heads than the photo, so its positions are scaled about the crown to fit the shared head.
    private func fit(_ p: (Float, Float)) -> (Float, Float) { (p.0 * 0.79, 1000 - 0.79 * (1000 - p.1)) }
    private func at(_ x: Float, _ y: Float, _ z: Float) -> V3 {
        let p = fit((x, y)), v = 0.789 + (p.1 - 826) / 820
        return V3(p.0 / 820 / narrow(v), v, z)
    }
    private func sheetBangs(_ list: [([(Float, Float)], Float, Float)]) { bangs(list.map { ($0.0.map(fit), $0.1, $0.2) }, clear: 0.013) }
    func mark(_ p: [(Float, Float)], _ w: Float = 0.0011, _ color: V3? = nil, from view: View = .front) { stroke(p.map(fit), w, color ?? tint.hairDark * 0.72, from: view) }
    /// Locks all the way round the back, from the crown to `bottom`. `reach` is how far out they sit on the way down and at the tip.
    func curtain(_ count: Int, bottom: Float, reach: (Float, Float), jag: Float, wide: Float, dark: Float = 0, around: Float = 1.62, seed: Int = 0, flat: Float = 0.80) {
        for i in 0..<count {
            let a = around * (2 * Float(i) / Float(count - 1) - 1), sx = sin(a), sz = -cos(a)
            let j = Float((i * 5 + seed * 3) % 7) / 7 - 0.5, end = bottom + jag * j
            let k: Float = dark > 0.5 ? 0.93 : 1
            lock([V3(sx * 0.050, 0.964, sz * 0.055 - 0.008), V3(sx * 0.103 * k, 0.916, sz * 0.100 * k - 0.008), V3(sx * reach.0 * 0.98, 0.850, sz * reach.0 * flat - 0.006),
                  V3(sx * reach.0 * 1.04, mix(0.850, end, 0.55), sz * reach.0 * 1.02 * flat - 0.004), V3(sx * reach.1, end, sz * reach.1 * flat * 0.86 - 0.002)],
                 [(0.008, 0.005), (wide * 0.92, 0.009), (wide, 0.012), (wide * 0.72, 0.011), (0.0005, 0.0005)], dark: dark > 0 ? dark : max(0, j) * 0.35)
        }
    }
    func crownMarks() {
        mark([(-16, 984), (-40, 966), (-60, 934)]); mark([(12, 984), (42, 964), (62, 930)])
        mark([(-22, 978), (-14, 986), (-4, 988)], 0.0016); mark([(8, 988), (18, 984), (26, 975)], 0.0016)
    }

    private func shagLengths() {
        curtain(8, bottom: 0.740, reach: (0.108, 0.098), jag: 0.02, wide: 0.034, dark: 0.9, around: 0.95)
        curtain(10, bottom: 0.728, reach: (0.120, 0.112), jag: 0.045, wide: 0.030, around: 1.02, seed: 1, flat: 1.0)
        curtain(8, bottom: 0.790, reach: (0.124, 0.134), jag: 0.045, wide: 0.031, around: 1.02, seed: 2, flat: 0.86)
        for s in [Float(-1), 1] {
            let w: Float = s < 0 ? 0 : 8
            // One flat lock before the ear, then loose hair behind it.
            lock([at(s * 78, 962, 0.026), at(s * 98, 905, 0.012), at(s * 99, 835, 0.006), at(s * 72, 716 + w, 0.026)], [(0.010, 0.005), (0.018, 0.010), (0.017, 0.010), (0.0005, 0.0005)])
            lock([at(s * 82, 925, 0.040), at(s * 90, 870, 0.032), at(s * 88, 820, 0.032), at(s * 80, 792 - w, 0.040)], [(0.006, 0.004), (0.011, 0.007), (0.008, 0.006), (0.0005, 0.0005)], dark: 0.12)
            lock([at(s * 98, 900, -0.047), at(s * 108, 850, -0.056), at(s * 106, 790, -0.056), at(s * 86, 716 + w, -0.044)], [(0.010, 0.006), (0.019, 0.011), (0.018, 0.011), (0.0005, 0.0005)], dark: 0.12)
            lock([at(s * 98, 905, -0.050), at(s * 112, 868, -0.066), at(s * 126, 846, -0.098), at(s * 148, 844 - w, -0.140)], [(0.008, 0.005), (0.013, 0.009), (0.009, 0.007), (0.0005, 0.0005)])
            lock([at(s * 104, 850, -0.052), at(s * 114, 800, -0.062), at(s * 119, 768, -0.082), at(s * 136, 752 + w, -0.116)], [(0.008, 0.005), (0.016, 0.010), (0.011, 0.008), (0.0005, 0.0005)], dark: 0.12)
        }
        lock([at(-66, 955, 0.070), at(-104, 942, 0.098), at(-128, 942, 0.124), at(-152, 955, 0.150)], [(0.006, 0.004), (0.009, 0.005), (0.005, 0.004), (0.0005, 0.0005)])
    }
    private func shag() {
        fringe()
        shagLengths()
        crownMarks(); flecks()
        for x in [Float(-70), -35, 0, 35, 70] { mark([(x * 0.6, 960), (x, 900), (x * 1.05, 830)], from: .back) }
        looseSides(806)
    }

    private func bobLengths() {
        // Built like Original's back hair, cut short: overlapping locks that thin out to uneven tips.
        for s in [Float(-1), 1] {
            for layer in 0..<2 {
                let count = layer == 0 ? 5 : 7, k: Float = layer == 0 ? 0.92 : 1
                for i in 0..<count {
                    let u = Float(i) / Float(count - 1), a = 0.08 + u * 0.92, sx = s * sin(a) * k, sz = -cos(a) * k
                    let jag = Float((i * 5 + layer * 3 + (s > 0 ? 2 : 0)) % 7) / 7 - 0.5
                    let end = (layer == 0 ? 0.782 : 0.768) + jag * 0.020
                    lock([V3(sx * 0.050, 0.964, sz * 0.055 - 0.008), V3(sx * 0.103, 0.916, sz * 0.104 - 0.008), V3(sx * 0.129, 0.856, sz * 0.112 - 0.006), V3(sx * 0.135, 0.812, sz * 0.107 - 0.004), V3(sx * (0.122 + jag * 0.012), end, sz * (0.090 + jag * 0.016) - 0.002)],
                         [(0.008, 0.005), (0.026, 0.009), (0.028, 0.011), (0.020, 0.009), (0.0005, 0.0005)], dark: layer == 0 ? 0.9 : max(0, jag) * 0.3)
                }
            }
        }
        for s in [Float(-1), 1] {
            let w: Float = s < 0 ? 0 : 6
            // One flat lock before the ear, then loose hair behind it.
            lock([at(s * 78, 962, 0.026), at(s * 98, 905, 0.012), at(s * 99, 835, 0.006), at(s * 88, 752 + w, 0.018)], [(0.010, 0.005), (0.018, 0.010), (0.017, 0.010), (0.0005, 0.0005)])
            lock([at(s * 82, 925, 0.040), at(s * 90, 870, 0.032), at(s * 88, 820, 0.032), at(s * 80, 800 - w, 0.040)], [(0.006, 0.004), (0.011, 0.007), (0.008, 0.006), (0.0005, 0.0005)], dark: 0.12)
            // Behind the ear: two slim locks, one tucking in and one falling straight.
            lock([at(s * 98, 905, -0.050), at(s * 117, 850, -0.060), at(s * 120, 805, -0.056), at(s * 106, 764 + w, -0.036)], [(0.008, 0.006), (0.015, 0.010), (0.012, 0.009), (0.0005, 0.0005)], dark: 0.12)
            lock([at(s * 100, 905, -0.070), at(s * 120, 850, -0.080), at(s * 124, 805, -0.080), at(s * 114, 756 + w, -0.062)], [(0.008, 0.006), (0.014, 0.010), (0.012, 0.009), (0.0005, 0.0005)])
            // Flicks: a fine one lifting off the back, a shorter one below it.
            lock([at(s * 92, 900, -0.086), at(s * 108, 866, -0.106), at(s * 122, 842, -0.124), at(s * 142, 832 + w, -0.146)], [(0.004, 0.004), (0.0060, 0.005), (0.0036, 0.003), (0.0005, 0.0005)])
            lock([at(s * 104, 840, -0.080), at(s * 116, 808, -0.098), at(s * 124, 786, -0.108), at(s * 136, 774 - w, -0.116)], [(0.005, 0.004), (0.0080, 0.006), (0.0050, 0.004), (0.0005, 0.0005)])
        }
        lock([at(-66, 948, 0.070), at(-104, 934, 0.098), at(-128, 932, 0.124), at(-152, 944, 0.150)], [(0.006, 0.004), (0.009, 0.005), (0.005, 0.004), (0.0005, 0.0005)])
        hairs([([at(104, 930, 0.010), at(128, 905, 0.008), at(140, 875, 0.006), at(142, 850, 0.004)], 0.0017), ([at(-104, 925, 0.010), at(-130, 895, 0.008), at(-138, 865, 0.006), at(-136, 838, 0.004)], 0.0017)])
    }
    private func choppyBob() {
        fringe()
        bobLengths()
        crownMarks(); flecks()
        // Two crossed pairs of hairpins.
        let pin = rgb(62, 46, 48)
        for (x, y) in [(Float(84), Float(908)), (87, 876)] {
            for tilt in [Float(1), -1] {
                let bar = (-2...2).map { i -> V3 in
                    let f = Float(i) / 2, turn = (x - 32) / 62 + 0.38 + f * 0.26, h = at(0, y + f * 11 * tilt, 0).y
                    return V3(sin(turn) * 0.1130, h, cos(turn) * 0.1200 - 0.004)
                }
                attach(strand(bar, [(0.0026, 0.0016), (0.0026, 0.0016)], color: pin, steps: 12, segments: 8, out: hairOut), to: head, hairMaterial, nil)
            }
        }
        for (x, y, long) in [(Float(-52), Float(826), Float(46)), (-18, 812, 34), (24, 830, 52), (62, 815, 38)] { mark([(x * 0.94, y + long / 2), (x, y), (x * 1.03, y - long / 2)], from: .back) }
        for view in [View.right, .left] { mark([(-30, 962), (-52, 915), (-58, 868)], from: view); mark([(-74, 850), (-80, 815), (-76, 785)], from: view) }
    }

    /// Long thin locks in front of the ears.
    func framing(_ tip: Float) {
        for s in [Float(-1), 1] {
            let w: Float = s < 0 ? 0 : 8
            lock([at(s * 76, 962, 0.026), at(s * 95, 905, 0.012), at(s * 92, 830, 0.006), at(s * 78, 775, 0.014), at(s * 64, tip + w, 0.030)], [(0.010, 0.005), (0.018, 0.010), (0.017, 0.010), (0.0005, 0.0005)])
            lock([at(s * 80, 915, 0.040), at(s * 87, 860, 0.032), at(s * 85, 800, 0.034), at(s * 74, tip + 26 - w, 0.046)], [(0.006, 0.004), (0.010, 0.007), (0.009, 0.007), (0.0005, 0.0005)], dark: 0.22)
        }
    }
    /// The parting and combed lines at the back of tied-up hair.
    func combed(_ sides: [Float]) {
        mark([(0, 985), (6, 962), (-5, 940), (6, 915), (-5, 890), (4, 862), (-3, 835), (0, 805)], 0.0013, from: .back)
        for s in sides { for (y0, y1) in [(Float(968), Float(945)), (940, 930), (905, 918), (868, 902), (830, 888)] { mark([(s * 16, y0), (s * 48, (y0 + y1) / 2 + 4), (s * 80, y1)], 0.0010, from: .back) } }
    }

    /// Lines drawn back toward the ties, as seen from the side.
    func combedSides(both: Bool) {
        for view in both ? [View.right, .left] : [.left] {   // the ponytail hides her other side
            for (a, y0, b, y1) in [(Float(-6), Float(966), Float(-52), Float(948)), (-14, 928, -50, 926), (-16, 898, -52, 908), (-44, 850, -66, 886), (-58, 830, -82, 872)] {
                mark([(a, y0), ((a + b) / 2, (y0 + y1) / 2 + 3), (b, y1)], 0.0011, from: view)
            }
        }
    }
    /// Strands down the side of loose hair.
    func looseSides(_ low: Float) {
        for view in [View.right, .left] {
            for (x, top) in [(Float(-34), Float(968)), (-60, 955), (-84, 930)] { mark([(x * 0.7, top), (x, 900), (x * 1.05, low + abs(x) * 0.1)], from: view) }
        }
    }

    private func spaceBuns() {
        fringe()
        framing(716)
        for s in [Float(-1), 1] {
            let c = V3(s * 0.111, 0.934, -0.087), r: Float = 0.045
            attach(ball(c, V3(r, r * 1.04, r), color: tint.hair), to: head, hairMaterial, line)
            // Wound round and round, seen from any side.
            for k in 0..<7 {
                let turn = Float(k) / 7 * 2 * .pi
                let path = (0...8).map { i -> V3 in
                    let t = Float(i) / 8, tilt = mix(0.25, 1.5, t), a = turn + t * 1.9
                    let axis = normalize(V3(s * 0.72, 0.10, 0.25)), u = normalize(cross(axis, V3(0, 1, 0))), v = cross(axis, u)
                    return c + (axis * cos(tilt) + (u * cos(a) + v * sin(a)) * sin(tilt)) * r * 1.015
                }
                attach(strand(path, [(0.0003, 0.0003), (0.0012, 0.0006), (0.0010, 0.0006), (0.0003, 0.0003)], color: tint.hairDark * 0.72, steps: 20, segments: 6) { $0 - c }, to: head, hairMaterial, nil)
            }
            hairs([([c + V3(s * -0.010, 0.030, 0.01), c + V3(s * -0.004, 0.055, 0.01), c + V3(s * -0.022, 0.066, -0.004), c + V3(s * -0.036, 0.068, -0.020)], 0.0022),
                   ([c + V3(s * 0.020, 0.028, -0.01), c + V3(s * 0.042, 0.030, -0.030), c + V3(s * 0.052, 0.012, -0.044), c + V3(s * 0.052, -0.004, -0.044)], 0.0020),
                   ([c + V3(s * 0.010, -0.032, 0), c + V3(s * 0.026, -0.044, -0.018), c + V3(s * 0.040, -0.046, -0.034), c + V3(s * 0.054, -0.040, -0.050)], 0.0022),
                   ([c + V3(s * -0.004, -0.032, 0), c + V3(s * 0.012, -0.056, -0.006), c + V3(s * 0.016, -0.080, -0.010), c + V3(s * 0.008, -0.104, -0.006)], 0.0024)])
        }
        crownMarks(); flecks(); combed([-1, 1]); combedSides(both: true)
    }

    private func sidePonytail() {
        fringe()
        framing(728)
        lock([at(-88, 900, 0.010), at(-106, 870, 0.008), at(-120, 842, 0.006), at(-134, 816, 0.002)], [(0.006, 0.004), (0.010, 0.006), (0.007, 0.005), (0.0005, 0.0005)])
        lock([at(-66, 948, 0.070), at(-104, 934, 0.098), at(-128, 932, 0.124), at(-152, 944, 0.150)], [(0.006, 0.004), (0.009, 0.005), (0.005, 0.004), (0.0005, 0.0005)])
        // The tail leaves a dark tie high on her left, arcs out and hangs in waves behind the shoulder.
        for (dx, dz, top, end, turn, wide, dark) in [
            (-16, 0.012, -8, 676, -6, 0.025, 0.55), (0, 0.000, 0, 622, 26, 0.028, 0), (14, -0.010, 4, 690, 40, 0.024, 0.10), (-6, -0.022, 2, 650, 10, 0.024, 0.30), (6, 0.016, -4, 655, 8, 0.021, 0)] as [(Float, Float, Float, Float, Float, Float, Float)] {
            lock([at(102, 925, -0.068), at(134 + dx * 0.4, 946 + top, -0.090 + dz), at(152 + dx, 900 + top, -0.108 + dz), at(136 + dx, 825, -0.100 + dz), at(158 + dx, 750, -0.122 + dz), at(144 + dx, (750 + end) / 2, -0.108 + dz), at(148 + dx + turn, end, -0.132 + dz)],
                 [(0.009, 0.007), (wide * 0.75, 0.011), (wide, 0.014), (wide * 1.05, 0.014), (wide * 0.75, 0.011), (0.0005, 0.0005)], dark: dark)
        }
        let knot = at(102, 922, -0.066)
        attach(ball(V3(knot.x * narrow(knot.y), knot.y, knot.z), V3(0.012, 0.023, 0.021), color: rgb(74, 58, 54)), to: head, hairMaterial, line)
        hairs([([at(112, 940, -0.080), at(130, 966, -0.092), at(150, 974, -0.112), at(168, 966, -0.140)], 0.0022), ([at(166, 920, -0.114), at(188, 890, -0.118), at(192, 860, -0.120), at(184, 828, -0.122)], 0.0018),
               ([at(168, 830, -0.124), at(184, 800, -0.124), at(196, 784, -0.124), at(216, 780, -0.124)], 0.0020), ([at(166, 740, -0.124), at(178, 712, -0.124), at(190, 706, -0.124), at(206, 712, -0.124)], 0.0018)])
        crownMarks(); flecks(); combed([-1, 1]); combedSides(both: false)
        for x in [Float(-88), -104, -122] { mark([(x, 930), (x - 10, 880), (x, 815), (x - 20, 750)], 0.0012, from: .right) }
    }
}
