import SceneKit

/// The other four outfits, traced from the character sheet. Positions are the sheet's own, in thousandths of its figures' height.
extension Body {
    typealias Line = [(Float, Float)]
    private static let shirt = rgb(212, 205, 196), gold = rgb(196, 178, 122), tie = rgb(48, 48, 52), scuff = rgb(96, 84, 76)

    private func fit(_ p: (Float, Float)) -> (Float, Float) {
        // Her chest is a little longer than the sheet's.
        let y = p.1 / 1000, h = y > 0.545 ? min(0.545 + (y - 0.545) * stretch / 1.07, [.cardigan, .vest, .shirt, .pinafore, .suit].contains(style.top) ? 0.763 : 1) : y
        return (p.0 * 0.88, (h + 0.010) * 1025)
    }
    func flip(_ s: Float, _ l: Line) -> Line { l.map { (s * $0.0, $0.1) } }
    /// A piece of cloth between two edges, with an inked border.
    func patch(_ a: Line, _ b: Line, _ lift: Float, _ color: V3, front: Bool = true, border: Float = 1.7, columns: Int32 = 16, print: Pattern = .plain) {
        let a = a.map(fit), b = b.map(fit)
        if border > 0 {
            var p = a.map { SIMD2($0.0, $0.1) }, q = b.map { SIMD2($0.0, $0.1) }
            for i in p.indices {
                let d = q[i] - p[i], n = simd_length(d) > 0.01 ? simd_normalize(d) : .zero
                p[i] -= n * border; q[i] += n * border
            }
            let n = p.count - 1
            func along(_ d: SIMD2<Float>) -> SIMD2<Float> { simd_length(d) > 0.01 ? simd_normalize(d) * border : .zero }
            let up = along((p[0] + q[0]) - (p[1] + q[1])), down = along((p[n] + q[n]) - (p[n - 1] + q[n - 1]))
            p[0] += up; q[0] += up; p[n] += down; q[n] += down
            sheet(p.map { ($0.x, $0.y) }, q.map { ($0.x, $0.y) }, lift, columns: columns, front: front) { _, _ in Body.ink }
        }
        sheet(a, b, lift + (border > 0 ? 0.0010 : 0), columns: print == .plain ? columns : 72, front: front) { x, y in print.on(color, x / 892, y / 1000) }
    }
    func ink(_ l: Line, _ w: Float = 0.0007, _ color: V3? = nil, lift: Float = 0.0022, front: Bool = true) { pen(l.map(fit), w, lift, color ?? Body.ink, front: front) }
    func button(_ x: Float, _ y: Float, _ r: Float, _ color: V3) {
        let p = fit((x, y)), c = on(p.0, p.1, 0.004)
        attach(ball(c, V3(r, c.y < 0.545 ? r / hem : r, 0.0028), color: color), to: chest, fabric, fabricLine)
    }
    private func throat() {
        attach(stack([(0.712, 0.0255, 0.027, 0.029), (0.81, 0.0225, 0.0245, 0.027)], color: Body.skin * V3(0.92, 0.87, 0.86)), to: chest, plain, line)
    }
    /// Shirt collar: a band round the neck and two points in front.
    func shirtCollar(_ color: V3) {
        var band = stack([(0.712, 0.046, 0.046, 0.050), (0.728, 0.038, 0.040, 0.044), (0.737, 0.034, 0.036, 0.040), (0.7385, 0.030, 0.031, 0.036)], color: color, segments: 48)
        for i in band.points.indices where band.points[i].z > 0 && abs(band.points[i].x) < 0.026 { band.colors[i] = Body.skin * V3(0.92, 0.87, 0.86) }
        attach(band, to: chest, plain, line)
        patch([(-32, 756), (-24, 716), (-1, 682)], [(32, 756), (24, 716), (1, 682)], 0.0040, Body.skin * V3(0.95, 0.91, 0.90), border: 0)
        for s in [Float(-1), 1] { patch(flip(s, [(33, 755), (30, 730), (23, 709)]), flip(s, [(48, 748), (58, 720), (65, 690)]), 0.0085, color) }
    }
    private func necktie(_ knot: Float, _ wide: Float, _ end: Float) {
        if style.top != .vest { loose = hang(knot - 26, end) }   // that one is tucked into the vest
        defer { loose = nil }
        for s in [Float(-1), 1] { patch(flip(s, [(4, knot), (22, knot + 26), (36, knot + 40)]), flip(s, [(10, knot - 12), (30, knot + 10), (44, knot + 28)]), 0.0062, Body.tie, columns: 6) }
        patch([(-7, knot - 24), (-wide * 0.72, mix(knot - 24, end, 0.42)), (-wide, end + 42), (-0.5, end)], [(7, knot - 24), (wide * 0.72, mix(knot - 24, end, 0.42)), (wide, end + 42), (0.5, end)], 0.0066, Body.tie)
        patch([(-14, knot + 2), (-9, knot - 26)], [(14, knot + 2), (9, knot - 26)], 0.0084, Body.tie * 1.12)
        stripes(knot - 24, wide, end)
    }
    func hang(_ knot: Float, _ end: Float) -> (V3) -> Float { Body.hanging(on(0, fit((0, knot)).1, 0).y, on(0, fit((0, end)).1, 0).y) }
    /// Slanting stripes down a tie.
    private func stripes(_ top: Float, _ wide: Float, _ end: Float) {
        let color = style.top == .blazer ? rgb(142, 74, 82) : style.top == .cardigan ? rgb(132, 114, 140) : rgb(156, 142, 108)
        for y in stride(from: top - 16, to: end + 40, by: -26) {
            let t = (top - y) / (top - end - 42), w = mix(6.0, wide * 0.90, t) - 1.5
            for (d, thick) in [(Float(0), Float(4.5)), (-8, 1.6)] {
                patch([(-w, y + w * 0.35 + d), (0, y + d), (w, y - w * 0.35 + d)], [(-w, y + w * 0.35 + d - thick), (0, y + d - thick), (w, y - w * 0.35 + d - thick)], 0.0086, color, border: 0, columns: 3)
            }
        }
    }
    /// Knitted ribs round the hem.
    func ribs(_ top: Float, _ bottom: Float, _ color: V3) {
        for front in [true, false] {
            for x in stride(from: Float(-126), through: 126, by: 12) { ink([(x, top), (x, bottom)], 0.0006, color, lift: 0.0012, front: front) }
            ink([(-142, top + 5), (0, top + 1), (142, top + 5)], 0.0009, color * 0.8, lift: 0.0014, front: front)
        }
    }
    /// `gap` cuts the front open below `under`: half the width of the opening at each height.
    func shell(_ color: V3, under: Float = 0, gap: ((Float) -> Float)? = nil) {
        let knitted = style.top == .sweater
        var cloth = stack(blouse, color: color, steps: style.topPattern == .plain || style.topPattern == .pinstripes ? 6 : 12, segments: style.topPattern == .plain && !knitted && gap == nil ? 112 : style.topPattern.round(240, 480) * (gap != nil && style.topPattern != .pinstripes ? 2 : 1))
        let print = style.top == .pinafore ? style.bottomPattern : style.topPattern
        for i in cloth.points.indices { let p = cloth.points[i], a = atan2(p.x, p.z); cloth.colors[i] = print.on(color, a * 0.11, p.y > 0.545 ? p.y * stretch : p.y * hem) * (knitted ? 0.92 + 0.12 * abs(sin(a * 26 + 0.8 * sin(p.y * 90))) : 1) }
        if let gap {
            for i in cloth.points.indices { let p = cloth.points[i], g = gap(p.y); if p.z > 0 && p.y < under && abs(abs(p.x) - g) < 0.0010 { cloth.points[i].x = p.x < 0 ? -g : g } }
            let floor = blouse[0].0 + 0.0005   // open underneath as well
            func cut(_ p: V3) -> Bool { p.y < floor || p.z > 0 && p.y < under && abs(p.x) < gap(p.y) + 0.0002 }
            let all = cloth.tris; cloth.tris = []
            for i in stride(from: 0, to: all.count, by: 3) where !(0..<3).allSatisfy({ cut(cloth.points[Int(all[i + $0])]) }) { cloth.tris += all[i..<i + 3] }
        }
        attach(shaded(cloth) { p in (1.04 - 0.13 * smooth(0.055, 0.125, abs(p.x)) - 0.06 * smooth(0.62, 0.70, p.y)) * drape(p, from: 0.60, to: 0.44) }, to: chest, fabric, fabricLine)
    }

    func dress() {
        throat()
        switch style.top {
        case .sailor: break
        case .blazer: blazer()
        case .cardigan: cardigan()
        case .scarf: tatteredSailor()
        case .vest: sweaterVest()
        default: dressNew()
        }
    }

    private func blazer() {
        let hoodie = rgb(106, 102, 100), top = tint.top
        attach(stack([(0.372, 0.127, 0.116, 0.116), (0.376, 0.130, 0.119, 0.119), (0.400, 0.127, 0.116, 0.116), (0.430, 0.112, 0.104, 0.104), (0.440, 0.07, 0.06, 0.06)], color: hoodie, segments: 56), to: chest, fabric, fabricLine)
        shell(top)
        patch([(-44, 740), (-50, 680), (-46, 560), (-50, 480), (-58, 396)], [(44, 740), (50, 680), (46, 560), (50, 480), (58, 396)], 0.0024, hoodie)
        patch([(-34, 750), (-20, 712), (-1, 672)], [(34, 750), (20, 712), (1, 672)], 0.0040, Body.shirt)
        patch([(-24, 752), (-11, 716), (-1, 692)], [(24, 752), (11, 716), (1, 692)], 0.0056, Body.skin * V3(0.95, 0.91, 0.90))
        ink([(-1, 455), (0, 400)], 0.0008, lift: 0.0040)
        loose = hang(636, 456)
        patch([(-7, 636), (-14, 575), (-22, 497), (-0.5, 456)], [(7, 636), (14, 575), (22, 497), (0.5, 456)], 0.0050, Body.tie)
        patch([(-15, 664), (-9, 634)], [(15, 664), (9, 634)], 0.0068, Body.tie * 1.12)
        stripes(636, 22, 456)
        loose = nil
        // Breast pocket with a small crest.
        patch([(70, 612), (71, 604)], [(96, 614), (97, 606)], 0.0030, top * 1.30, border: 0.8)
        patch([(76, 598), (76, 584), (83.5, 574)], [(92, 598), (92, 584), (84.5, 574)], 0.0030, rgb(120, 58, 66), border: 0.9)
        ink([(84, 595), (84, 580)], 0.0009, Body.gold, lift: 0.0050); ink([(79, 588), (89, 588)], 0.0009, Body.gold, lift: 0.0050)
        for s in [Float(-1), 1] {
            patch(flip(s, [(48, 704), (49, 640), (46, 552)]), flip(s, [(70, 704), (90, 656), (48, 550)]), 0.0046, top * 1.16)
            ink(flip(s, [(88, 660), (74, 672), (82, 688)]), 0.0010, lift: 0.0064)
            ink(flip(s, [(34, 690), (37, 640), (35, 592)]), 0.0014, rgb(158, 154, 150), lift: 0.0046)
            ink(flip(s, [(36, 600), (35, 592), (35, 584)]), 0.0022, rgb(60, 56, 56), lift: 0.0050)
            patch(flip(s, [(84, 496), (86, 474)]), flip(s, [(118, 490), (118, 468)]), 0.0024, top * 1.08)
            ink(flip(s, [(76, 560), (80, 520), (78, 470)]), 0.0005, top * 0.6)
            // Hood edges, coming round from the back to meet under the tie.
            thick = true; attach(strand([V3(s * 0.010, 0.664, 0.079), V3(s * 0.040, 0.698, 0.059), V3(s * 0.066, 0.730, 0.030), V3(s * 0.062, 0.738, -0.030), V3(s * 0.020, 0.730, -0.066)], [(0.006, 0.004), (0.015, 0.007), (0.018, 0.009), (0.018, 0.010), (0.014, 0.010)], color: hoodie * 0.96, steps: 30) { V3($0.x, 0.05, $0.z + 0.01) }, to: chest, plain, line); thick = false
        }
        for y in [Float(530), 478] { button(58, y, 0.0062, Body.gold); ink([(-62, y), (-52, y - 1)], 0.0008) }
                // Hood lying on her back.
        thick = true; attach(stack([(0.618, 0.010, 0.006, 0.016), (0.630, 0.036, 0.008, 0.044), (0.660, 0.066, 0.010, 0.060), (0.690, 0.080, 0.012, 0.062), (0.716, 0.070, 0.012, 0.038), (0.732, 0.040, 0.010, 0.012)], z: -0.066, color: hoodie, segments: 36), to: chest, plain, line); thick = false
        ink([(0, 625), (0, 540), (0, 446)], 0.0009, front: false)
        patch([(-1, 446), (-9, 398)], [(1, 446), (9, 398)], 0.0016, rgb(24, 22, 28), front: false, border: 0.6)
        ink([(-46, 545), (-10, 532), (36, 542)], 0.0011, top * 0.66, front: false); ink([(10, 512), (30, 518), (50, 530)], 0.0010, top * 0.66, front: false)
    }

    private func cardigan() {
        let knit = tint.top, dark = knit * 0.62
        shell(knit)
        patch([(-44, 742), (-52, 690), (-39, 575), (-47, 470), (-42, 392)], [(44, 742), (52, 690), (39, 575), (47, 470), (42, 392)], 0.0022, rgb(196, 187, 177))
        patch([(-1, 452), (-20, 384)], [(1, 452), (20, 384)], 0.0040, tint.skirt, border: 1.2)
        ink([(-30, 650), (-26, 620), (-22, 605)], 0.0006, Body.scuff, lift: 0.0042); ink([(26, 640), (32, 625), (29, 612)], 0.0006, Body.scuff, lift: 0.0042)
        for s in [Float(-1), 1] {
            let inner: Line = [(46, 738), (54, 690), (41, 575), (49, 470), (58, 366)], outer: Line = [(61, 736), (69, 688), (55, 575), (64, 470), (75, 364)]
            patch(flip(s, inner), flip(s, outer), 0.0034, knit * 0.93, columns: 6)
            for y in stride(from: Float(724), through: 600, by: -11) {
                let t = (738 - y) / (738 - 366) * 4, i = min(3, Int(t)), f = t - Float(i)
                let a = mix(inner[i].0, inner[i + 1].0, f), b = mix(outer[i].0, outer[i + 1].0, f)
                ink(flip(s, [(a + 2, y), (b - 2, y)]), 0.0005, dark, lift: 0.0056)
            }
            patch(flip(s, [(80, 484), (82, 466)]), flip(s, [(114, 480), (114, 462)]), 0.0022, knit * 0.94)
            ink(flip(s, [(82, 464), (84, 412), (98, 402), (114, 410), (114, 460)]), 0.0007, dark)
            ink(flip(s, [(92, 600), (98, 560), (94, 520)]), 0.0010, dark)
            attach(pocketHatch(s * 100, 690, 0), to: chest, fabric, nil)
        }
        for (i, y) in [Float(566), 508, 450, 378].enumerated() { button([49, 53, 58, 66][i], y, 0.0050, rgb(70, 60, 58)); ink([(-[48, 52, 57, 65][i] - 3, y), (-[48, 52, 57, 65][i] + 3, y)], 0.0009, lift: 0.0058) }
        ribs(396, 368, dark)
        shirtCollar(rgb(206, 198, 188)); necktie(664, 23, 454)
        // Back: a rib round the neck, a deep fold and some honest wear.
        ink([(-60, 716), (0, 700), (60, 716)], 0.0009, dark, front: false)
        for x in stride(from: Float(-48), through: 48, by: 12) { ink([(x, 726), (x, 706)], 0.0005, dark, front: false) }
        ink([(-46, 474), (-6, 482), (28, 510), (52, 556)], 0.0024, knit * 0.78, front: false)
        for (x, y) in [(Float(-66), Float(672)), (52, 666), (-36, 600), (56, 474), (-78, 424), (70, 420)] { attach(pocketHatch(x, y, 0, front: false), to: chest, fabric, nil) }
    }
    /// A few quick scribbles where the wool is worn.
    private func pocketHatch(_ x: Float, _ y: Float, _ turn: Float, front: Bool = true) -> Mesh {
        var m = Mesh()
        for k in 0..<4 {
            let d = Float(k) * 5, a = fit((x + d - 9, y + d * 0.4 - 7)), b = fit((x + d - 2, y + d * 0.4 + 8))
            m.add(strand([on(a.0, a.1, 0.0016, front: front), on((a.0 + b.0) / 2, (a.1 + b.1) / 2, 0.0018, front: front), on(b.0, b.1, 0.0016, front: front)], [(0.0002, 0.0003), (0.0008, 0.0005), (0.0002, 0.0003)], color: Body.scuff, steps: 6, segments: 6) { V3($0.x, 0, $0.z) })
        }
        return m
    }

    private func sweaterVest() {
        let knit = tint.cloth, dark = knit * 0.60
        shell(knit)
        patch([(-66, 734), (-60, 686), (-33, 626), (-0.5, 588)], [(66, 734), (60, 686), (33, 626), (0.5, 588)], 0.0022, knit * 0.92)
        for s in [Float(-1), 1] {
            for i in 0..<11 {
                let t = Float(i) / 10, a = curve([V3(50, 726, 0), V3(47, 690, 0), V3(24, 642, 0), V3(3, 612, 0)], t), b = curve([V3(64, 722, 0), V3(59, 686, 0), V3(33, 630, 0), V3(3, 592, 0)], t)
                ink([(s * a.x, a.y), (s * b.x, b.y)], 0.0005, dark, lift: 0.0044)
            }
            ink(flip(s, [(84, 560), (88, 520), (84, 480)]), 0.0010, dark)
        }
        patch([(-51, 740), (-47, 690), (-23, 642), (-0.5, 612)], [(51, 740), (47, 690), (23, 642), (0.5, 612)], 0.0038, Body.shirt)
        // Ribbed armholes. They belong to the vest, so the shirt sleeves move freely inside them.
        for s in [Float(-1), 1] {
            func hole(_ a: Float, _ out: Float) -> V3 { V3(s * (0.0810 - 0.0050 * cos(a)), 0.689 + cos(a) * (0.0285 + out) / stretch, -0.002 + sin(a) * (0.0315 + out)) }
            func away(_ p: V3) -> V3 { V3(0, (p.y - 0.689) * stretch, p.z + 0.002) }
            attach(strand((0...32).map { hole(.pi + Float($0) / 32 * 2 * .pi, 0) }, [(0.0062, 0.0030), (0.0062, 0.0030)], color: knit * 0.90, steps: 64, segments: 14, out: away), to: chest, plain, line)
            for k in 0..<22 {
                let p = hole((Float(k) + 0.5) / 22 * 2 * .pi, 0.0033)
                crease([p - V3(0.0046, 0, 0), p, p + V3(0.0046, 0, 0)], 0.0006, dark, to: chest, out: away)
            }
        }
        ribs(416, 390, dark)
        // School stripes round the neck and hem.
        let wine = rgb(112, 58, 62), cream = rgb(206, 198, 178)
        for s in [Float(-1), 1] {
            ink(flip(s, [(63, 728), (59, 687), (32, 628), (1, 590)]), 0.0011, wine, lift: 0.0052)
        }
        for (y, color) in [(Float(0.4365), wine), (0.4435, cream)] {
            // Rings, so they run unbroken round her sides.
            func row(_ y: Float, _ out: Float) -> (Float, Float, Float, Float) {
                let i = max(0, (blouse.firstIndex { $0.0 > y } ?? 1) - 1), a = blouse[i], b = blouse[i + 1], t = (y - a.0) / (b.0 - a.0)
                return (y, mix(a.1, b.1, t) + out, mix(a.2, b.2, t) + out, mix(a.3, b.3, t) + out)
            }
            attach(stack([row(y - 0.0024, -0.002), row(y - 0.0018, 0.0014), row(y + 0.0018, 0.0014), row(y + 0.0024, -0.002)], color: color, steps: 3, segments: 112), to: chest, fabric, nil)
        }
        ink([(-52, 560), (-36, 508), (-8, 474), (26, 474)], 0.0024, knit * 0.76)
        attach(pocketHatch(52, 532, 0), to: chest, fabric, nil); attach(pocketHatch(66, 480, 0), to: chest, fabric, nil); attach(pocketHatch(-76, 470, 0), to: chest, fabric, nil)
        shirtCollar(rgb(222, 216, 207)); necktie(680, 15, 616)
        ink([(-60, 716), (0, 700), (60, 716)], 0.0009, dark, front: false)
        for x in stride(from: Float(-48), through: 48, by: 12) { ink([(x, 726), (x, 706)], 0.0005, dark, front: false) }
        ink([(-46, 494), (-8, 482), (28, 506), (52, 540)], 0.0024, knit * 0.76, front: false)
    }

    private func tatteredSailor() {
        let top = tint.top, red = rgb(142, 54, 60), stripe = rgb(136, 54, 62)
        attach(shaded(stack(blouse, color: top, steps: 8, segments: 48)) { p in (1.06 - 0.16 * smooth(0.045, 0.092, abs(p.x)) + 0.05 * smooth(0.60, 0.55, p.y)) * drape(p, from: 0.64, to: 0.56) }, to: chest, plain, line)
        for f in [[(-90, 640), (-78, 612), (-70, 590)], [(88, 640), (80, 606), (66, 584)], [(-60, 548), (-48, 566), (-34, 574)]] as [Line] { ink(f, 0.0011, top * 0.62) }
        patch([(-36, 750), (-30, 704)], [(36, 750), (30, 704)], 0.0014, Body.skin * V3(0.96, 0.92, 0.91), border: 0)
        ink([(-32, 703), (0, 705), (32, 703)], 0.0009, lift: 0.0024)
        for s in [Float(-1), 1] {
            patch(flip(s, [(32, 750), (21, 692), (0.5, 641)]), flip(s, [(102, 714), (60, 666), (2, 630)]), 0.0036, top * 0.94)
            for d in [Float(0), 8.5] {
                let band: Line = [(95 - d, 716 + d * 0.5), (57 - d * 0.5, 676 + d), (11, 643 + d)]
                sheet(flip(s, band.map { ($0.0 - 0.9, $0.1 + 1.2) }).map(fit), flip(s, band.map { ($0.0 + 0.9, $0.1 - 1.2) }).map(fit), 0.0062, columns: 3) { _, _ in stripe }
            }
            // Neckerchief.
            loose = hang(630, 540)
            patch(flip(s, [(5, 645), (38, 660), (74, 672)]), flip(s, [(7, 625), (34, 634), (66, 648)]), 0.0072, red)
            patch(flip(s, [(3, 626), (18, 590), (37, 536)]), flip(s, [(11, 630), (45, 594), (42, 548)]), 0.0078, red * 0.94)
            ink(flip(s, [(14, 612), (24, 596), (28, 580)]), 0.0009, red * 0.55, lift: 0.0096)
            loose = nil
            // Little tears at the hem.
            patch(flip(s, [(58, 548), (53, 531)]), flip(s, [(60, 548), (67, 531)]), 0.0014, tint.skirtDark, border: 0.8, columns: 4)
        }
        let k = fit((0, 634))
        attach(ball(on(k.0, k.1, 0.010), V3(0.0095, 0.0095, 0.007), color: red), to: chest, plain, line)
        for (x, y) in [(Float(70), Float(616)), (62, 604)] { attach(pocketHatch(x, y, 0), to: chest, plain, nil) }
        standingCollar(fill: top * 0.94, stripe: stripe)
        ink([(-20, 560), (14, 566), (40, 590)], 0.0014, top * 0.68, front: false)
        attach(pocketHatch(-52, 640, 0, front: false), to: chest, plain, nil)
    }

    // MARK: Sleeves and legs

    /// The back of a sailor collar as its own piece of cloth: it folds over the shoulders and stands away from her back lower down.
    private func standingCollar(fill: V3, stripe: V3) {
        let high: Float = 0.737, low: Float = 0.613, half: Float = 0.085
        func at(_ x: Float, _ y: Float, _ out: Float) -> V3 {
            let p = surface(x, y, front: false, lift: 0), t = max(0, (high - y) / (high - low)), flat = surface(x * mix(1, 0.62, smooth(0.1, 1, t)), y, front: false, lift: 0).z
            return V3(p.x + (x > 0 ? 1 : -1) * 0.004 * abs(x) / half, y, flat - 0.0045 - 0.024 * powf(t, 1.3) - out)
        }
        func piece(_ a: Float, _ b: Float, _ c: Float, _ d: Float, _ out: Float, _ color: V3, thick: Bool = false) -> Mesh {
            var m = Mesh(); let n: Int32 = 24, w = n + 1
            for layer in 0..<(thick ? 2 : 1) {
                for j in 0...n { for i in 0...n {
                    m.points.append(at(mix(a, c, Float(i) / Float(n)), mix(b, d, Float(j) / Float(n)), layer == 0 ? out : out - 0.0022)); m.colors.append(layer == 0 ? color : color * 0.62); m.uvs.append(.zero)
                } }
            }
            let under = w * w
            for j in 0..<n { for i in 0..<n {
                let k = j * w + i
                m.tris += [k, k + 1, k + w, k + 1, k + w + 1, k + w]
                if thick { m.tris += [k, k + w, k + 1, k + 1, k + w, k + w + 1].map { $0 + under } }
            } }
            if thick {
                let rim = (0..<n).map { $0 } + (0..<n).map { $0 * w + n } + (0..<n).map { n * w + n - $0 } + (0..<n).map { (n - $0) * w }
                for q in rim.indices { let e = rim[q], f = rim[(q + 1) % rim.count]; m.tris += [e, e + under, f, f, e + under, f + under] }
            }
            return m
        }
        attach(piece(-half, high, half, low, 0, fill, thick: true), to: chest, plain, line)
        for (inset, w) in [(Float(0.007), Float(0.0036)), (0.015, 0.0036)] {
            attach(piece(-half + inset, low + inset + w, half - inset, low + inset, 0.0012, stripe), to: chest, plain, nil)
            for s in [Float(-1), 1] {
                let a = s * (half - inset), b = s * (half - inset - w)
                let top: Float = inset < 0.01 ? 0.706 : 0.7125
                attach(piece(min(a, b), top, max(a, b), low + inset, 0.0012, stripe), to: chest, plain, nil)
                // On over the shoulder to meet the stripe in front.
                let front = inset < 0.01 ? fit((94, 716)) : fit((85.5, 720)), ridge = at(s * (half - inset - w / 2), top, 0.0012)
                let meet = on(s * front.0, front.1, 0.0066), over = (ridge + meet) / 2 + V3(s * 0.0035, 0.0068, 0)
                attach(strand([ridge + V3(0, -0.002, 0), over, meet], [(0.0019, 0.0007), (0.0019, 0.0007)], color: stripe, steps: 16, segments: 10) { _ in V3(s * 0.7, 0.7, 0) }, to: chest, plain, nil)
            }
        }
        // Over each shoulder, joining it to the front.
        for s in [Float(-1), 1] {
            attach(strand([V3(s * 0.034, 0.7375, 0), V3(s * 0.060, 0.7265, 0), V3(s * 0.086, 0.7065, 0)], [(0.013, 0.0035), (0.016, 0.0040), (0.013, 0.0035)], color: fill, steps: 16, segments: 20) { _ in V3(s * 0.4, 1, 0) }, to: chest, plain, nil)
        }
    }
    func finishSleeve(_ s: Float, _ wrist: V3, _ upper: SCNNode, _ lower: SCNNode, at: (Float) -> V3) {
        func ring(_ y: Float, _ a: Float, _ out: Float) -> V3 { V3(wrist.x + cos(a) * (0.0222 + out), y, wrist.z + sin(a) * (0.0250 + out)) }
        /// A sewn-on square of cloth on the outside of the arm.
        func mend(_ t: Float, _ out: Float, _ color: V3) {
            let a = at(t - 0.075), b = at(t + 0.075), turn: Float = 0.35, away = V3(s * cos(turn), 0, sin(turn))
            for (w, thick, grow, c) in [(Float(0.0165), Float(0.0010), Float(0.10), Body.ink), (0.0148, 0.0018, 0, color)] {
                let p = a + (a - b) * grow + away * out, q = b + (b - a) * grow + away * out
                attach(strand([p, (p + q) / 2, q], [(w, thick), (w, thick)], color: c, steps: 6, segments: 12) { _ in away }, to: upper, plain, nil)
            }
            for i in 0..<4 {
                let p = a + (b - a) * (Float(i) + 0.5) / 4 + away * (out + 0.002), side = V3(-sin(turn) * s, 0, cos(turn)) * 0.0150
                for e in [Float(-1), 1] { crease([p + side * e * 0.8, p + side * e, p + side * e * 1.25].map { $0 + away * 0.0012 }, 0.0009, Body.ink, to: upper) { _ in away } }
            }
        }
        switch style.top {
        case .blazer:
            // The jacket sleeve ends above the hoodie's cuff.
            attach(stack([(0.486, 0.0235, 0.026, 0.026), (0.488, 0.0272, 0.0300, 0.0300), (0.505, 0.0282, 0.0310, 0.0310), (0.520, 0.0270, 0.0300, 0.0300)], x: wrist.x, z: wrist.z - 0.001, color: tint.top), to: lower, plain, line)
            for y in [Float(0.496), 0.507] { attach(ball(V3(wrist.x + s * 0.0225, y, wrist.z - 0.021), V3(0.0036, 0.0036, 0.0036), color: rgb(196, 178, 122)), to: lower, plain, fine) }
        case .cardigan, .vest, .sweater, .hoodie, .bomber, .track:
            attach(stack([(0.453, 0.0185, 0.021, 0.021), (0.455, 0.0232, 0.026, 0.026), (0.487, 0.0245, 0.0272, 0.0272), (0.490, 0.019, 0.021, 0.021)], x: wrist.x, z: wrist.z, color: tint.cuff), to: lower, plain, line)
            for i in 0..<14 {
                let a = Float(i) / 14 * 2 * .pi
                crease([ring(0.457, a, 0.0014), ring(0.470, a, 0.0022), ring(0.484, a, 0.0026)], 0.0007, tint.cuff * 0.62, to: lower) { V3($0.x - wrist.x, 0, $0.z - wrist.z) }
            }
            if style.top == .cardigan { mend(0.60, 0.0365, s < 0 ? rgb(172, 146, 128) : rgb(158, 148, 138)) }
        case .scarf:
            if s > 0 { mend(0.42, 0.0335, rgb(146, 130, 122)) }
        case .jersey, .duffle, .trench, .pinafore, .slipped, .officer, .caped, .longcoat:
            // A plain turned cuff.
            attach(stack([(0.455, 0.0195, 0.022, 0.022), (0.457, 0.0252, 0.0282, 0.0282), (0.492, 0.0262, 0.0292, 0.0292), (0.494, 0.021, 0.023, 0.023)], x: wrist.x, z: wrist.z, color: style.top == .pinafore ? tint.top * 0.94 : tint.cuff), to: lower, plain, line)
        default: break
        }
    }

    func dressLeg(_ s: Float, _ x: Float, _ thigh: SCNNode, _ shin: SCNNode) {
        let sock = tint.sock
        if style.legs == .short {
            attach(shaded(stack([(0.062, 0.0178, 0.0212, 0.0212), (0.10, 0.0184, 0.0224, 0.0224), (0.150, 0.0230, 0.0258, 0.0322), (0.160, 0.0238, 0.0264, 0.0330), (0.1625, 0.0205, 0.023, 0.029)], x: x, z: -0.005, color: sock, segments: 36)) { p in 1.06 - 0.18 * smooth(0.006, 0.024, abs(p.x - x)) }, to: shin, plain, line)
        } else {
            // Loose socks, slumped into folds.
            let rows: [(Float, Float, Float, Float)] = [(0.060, 0.0215, 0.0250, 0.0250), (0.071, 0.0255, 0.0290, 0.0290), (0.081, 0.0225, 0.0265, 0.0265), (0.094, 0.0262, 0.0298, 0.0300), (0.106, 0.0232, 0.0270, 0.0280), (0.120, 0.0262, 0.0295, 0.0320), (0.134, 0.0245, 0.0280, 0.0325), (0.150, 0.0252, 0.0285, 0.0342), (0.163, 0.0262, 0.0292, 0.0350), (0.1655, 0.0215, 0.024, 0.030)]
            attach(shaded(stack(rows, x: x, z: -0.005, color: sock, steps: 6, segments: 36)) { p in 1.04 - 0.12 * smooth(0.008, 0.026, abs(p.x - x)) }, to: shin, plain, line)
            func skin(_ y: Float, _ dx: Float) -> V3 {
                var i = 0
                while i < rows.count - 2 && y > rows[i + 1].0 { i += 1 }
                let f = (y - rows[i].0) / (rows[i + 1].0 - rows[i].0), w = mix(rows[i].1, rows[i + 1].1, f), d = mix(rows[i].2, rows[i + 1].2, f)
                return V3(x + dx, y, -0.005 + d * sqrt(max(0, 1 - (dx / w) * (dx / w))) + 0.0010)
            }
            for dx in [Float(-0.016), -0.008, 0, 0.008, 0.016] { crease([skin(0.162, dx), skin(0.155, dx), skin(0.148, dx)], 0.0007, sock * 0.6, to: shin) { _ in V3(0, 0, 1) } }
            for (y, d) in [(Float(0.121), Float(1)), (0.096, -1), (0.076, 1)] { crease([skin(y + 0.006 * d, -0.014), skin(y - 0.003, -0.002), skin(y + 0.002, 0.012)], 0.0011, sock * 0.62, to: shin) { _ in V3(0, 0, 1) } }
        }
        if style.bandage && style.bottom == .skirt && s < 0 {
            // Bandage above the knee.
            let wrap = rgb(224, 217, 208)
            attach(stack([(0.262, 0.0265, 0.0310, 0.0310), (0.264, 0.0285, 0.0335, 0.0335), (0.296, 0.0300, 0.0358, 0.0358), (0.298, 0.0275, 0.0330, 0.0330)], x: x, z: -0.002, color: wrap, segments: 36), to: thigh, plain, line)
            for (y0, y1) in [(Float(0.286), Float(0.290)), (0.280, 0.274), (0.268, 0.273)] {
                crease([-0.020, -0.010, 0, 0.010, 0.020].map { dx in V3(x + dx, mix(y0, y1, dx / 0.04 + 0.5), -0.002 + 0.0352 * sqrt(max(0, 1 - (dx / 0.0295) * (dx / 0.0295)))) }, 0.0008, Body.ink, to: thigh) { _ in V3(0, 0, 1) }
            }
        }
        if style.plaster {
            for k in 0..<3 where s < 0 { let d = Float(k) * 0.005; crease([V3(x - 0.008 + d, 0.238, 0.0285), V3(x - 0.005 + d, 0.232, 0.0290), V3(x - 0.003 + d, 0.226, 0.0285)], 0.0008, rgb(150, 84, 78), to: thigh) { _ in V3(0, 0, 1) } }
        }
    }
}
