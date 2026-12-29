import SceneKit
import simd

/// Cuts. The first five keep the names of the characters they came with, so saved presets still open.
enum Hair: String, Choice {
    case original, blazer, buns, bob, ponytail
    case pixie, rounded, neatBob, lob, layered, long, hime, waves, curls, mullet, wolf, wild
    case crop, tousled, spiky, shoulderTail, swept, slicked
    var label: String {
        switch self {
        case .original: "Long and Messy"
        case .blazer: "Shag"
        case .buns: "Space Buns"
        case .bob: "Choppy Bob"
        case .ponytail: "Side Ponytail"
        case .pixie: "Pixie"
        case .rounded: "Short and Round"
        case .neatBob: "Neat Bob"
        case .lob: "Long Bob"
        case .layered: "Long Layers"
        case .long: "Long and Straight"
        case .hime: "Hime Cut"
        case .waves: "Soft Waves"
        case .curls: "Curls"
        case .mullet: "Mullet"
        case .wolf: "Wolf Cut"
        case .wild: "Wild Bedhead"
        case .crop: "Short Crop"
        case .tousled: "Short and Tousled"
        case .spiky: "Short and Spiky"
        case .shoulderTail: "Short with a Thin Tail"
        case .swept: "Swept Up, Pale Streak"
        case .slicked: "Slicked Back"
        }
    }
    /// Short at the back and sides, so the ears and nape show.
    var cropped: Bool { [.crop, .tousled, .spiky, .shoulderTail, .swept, .slicked].contains(self) }
    var designed: Bool { [.original, .blazer, .buns, .bob, .ponytail].contains(self) }
    /// Where the tips hang, in the hair's own heights: the chin is at 0.78 and the shoulders near 0.68.
    var tip: Float {
        switch self {
        case .pixie: 0.825
        case .crop, .tousled, .spiky, .shoulderTail, .swept, .slicked: 0.846
        case .rounded: 0.795
        case .neatBob, .bob: 0.762
        case .blazer, .curls: 0.725
        case .lob, .wild: 0.700
        case .mullet, .wolf: 0.620
        case .original, .buns, .ponytail, .layered, .waves: 0.570
        case .long, .hime: 0.500
        }
    }
    /// How uneven the tips are.
    var jag: Float {
        switch self {
        case .neatBob, .hime: 0.004
        case .rounded, .lob, .long: 0.012
        case .waves: 0.030
        case .wild: 0.090
        case .wolf: 0.070
        default: 0.045
        }
    }
    /// How far a lock swings from side to side on its way down, and how often.
    var wave: (Float, Float) { switch self { case .waves: (0.0085, 2.3); case .curls: (0.0105, 4.2); case .wild: (0.0070, 2.2); case .layered: (0.0030, 1.4); case .wolf: (0.0045, 1.8); default: (0, 0) } }
    var full: Float { switch self { case .curls: 1.13; case .wild: 1.10; case .waves: 1.05; case .rounded: 1.04; default: 1 } }
    var ownFringe: Fringe { switch self { case .pixie, .rounded, .crop, .spiky: .side; case .neatBob, .hime: .blunt; case .waves, .shoulderTail: .curtain; case .swept, .slicked: .back; default: .wispy } }
}
enum Fringe: String, Choice { case original, blunt, short, wispy, curtain, side, back
    var label: String {
        switch self {
        case .original: "As Cut"
        case .blunt: "Straight Across"
        case .short: "Very Short"
        case .wispy: "Wispy"
        case .curtain: "Curtain"
        case .side: "Swept Aside"
        case .back: "Combed Back"
        }
    }
}
enum Tied: String, Choice { case original, high, low, side, twins, lowTwins, braids, sideBraid, bun, lowBun, buns, lowBuns, halfTail, halfBun, halfTwins, ribbon, twist, crown
    var label: String {
        switch self {
        case .original: "As Cut"
        case .high: "High Ponytail"
        case .low: "Low Ponytail"
        case .side: "Side Tail"
        case .twins: "Twin Tails"
        case .lowTwins: "Low Twin Tails"
        case .braids: "Twin Braids"
        case .sideBraid: "Side Braid"
        case .bun: "Top Bun"
        case .lowBun: "Low Bun"
        case .buns: "Two Buns"
        case .lowBuns: "Two Low Buns"
        case .halfTail: "Half-Up Ponytail"
        case .halfBun: "Half-Up Bun"
        case .halfTwins: "Half-Up Twin Tails"
        case .ribbon: "Half-Up with Ribbon"
        case .twist: "Half-Up Twist"
        case .crown: "Crown Braid"
        }
    }
    /// The rest hangs loose below it.
    var half: Bool { [.halfTail, .halfBun, .halfTwins, .ribbon, .twist, .crown].contains(self) }
}
extension Headwear {
    /// Covers the top of her head.
    var covers: Bool { [.beanie, .cap, .beret, .witch].contains(self) }
}
extension Style {
    /// Nothing can be tied on top of her head under a hat, so it moves down.
    var tie: Tied {
        guard headwear.covers else { return tied }
        switch tied {
        case .high: return .low
        case .twins: return .lowTwins
        case .bun: return .lowBun
        case .buns: return .lowBuns
        case .halfTail, .halfBun, .halfTwins, .crown: return .ribbon
        default: return tied
        }
    }
    var gathered: Bool { tie == .original ? hair == .buns || hair == .ponytail : !tie.half }
}

extension Body {
    private var dark: V3 { tint.hairDark }

    func buildSalon() {
        // Slicked back it is all one piece, unless a fringe or a tie was picked for it.
        if style.hair == .slicked && style.tie == .original && [.original, .back].contains(style.fringe) { slickedBack(); flecks(); if style.tufts { tufts() }; return }
        fringe()
        let tie = style.tie
        if tie == .original || tie.half { looseHair() } else { framing(style.hair.tip > 0.76 ? 800 : 728); combed([-1, 1]); combedSides(both: true) }
        if tie == .original { looseEnds() }
        crownMarks(); flecks()
        if style.tufts { tufts() }
        if [.original, .wolf, .wild, .layered].contains(style.hair) { wisps() }
        let tip = style.hair.tip, long = max(0.13, 0.880 - tip)
        switch tie {
        case .original: break
        case .high: tail(V3(0, 0.972, -0.098), [V3(0, 0.996, -0.132), V3(0, 0.940, -0.172)], long * 1.15, group: 5)
        case .low: tail(V3(0, 0.822, -0.088), [V3(0, 0.806, -0.112), V3(0, 0.770, -0.130)], long * 0.9, group: 5)
        case .side: tail(V3(0.092, 0.812, -0.030), [V3(0.114, 0.790, -0.010), V3(0.122, 0.745, 0.034)], long * 0.75, group: 3, forward: true)
        case .twins: for s in [Float(-1), 1] { tail(V3(s * 0.093, 0.948, -0.050), [V3(s * 0.126, 0.966, -0.060), V3(s * 0.160, 0.905, -0.064)], long * 1.05, group: s < 0 ? 4 : 6, slim: 0.86) }
        case .lowTwins: for s in [Float(-1), 1] { tail(V3(s * 0.098, 0.812, -0.036), [V3(s * 0.124, 0.792, -0.018), V3(s * 0.132, 0.745, 0.030)], long * 0.75, group: s < 0 ? 2 : 3, slim: 0.80, forward: true) }
        case .braids: for s in [Float(-1), 1] { braid([V3(s * 0.098, 0.818, -0.034), V3(s * 0.122, 0.780, -0.004), V3(s * 0.126, 0.725, 0.052), V3(s * 0.112, 0.800 - max(0.13, long * 0.78), 0.090)], group: s < 0 ? 2 : 3, 0.0215) }
        case .sideBraid: braid([V3(0.094, 0.822, -0.044), V3(0.124, 0.780, -0.008), V3(0.122, 0.720, 0.058), V3(0.100, 0.800 - max(0.14, long * 0.85), 0.096)], group: 3, 0.0265)
        case .bun: knot(V3(0, 1.012, -0.050), 0.048, away: V3(0, 1, -0.2)); tuft(V3(0, 1.040, -0.055))
        case .lowBun: knot(V3(0, 0.832, -0.122), 0.049, away: V3(0, -0.1, -1))
        case .buns: for s in [Float(-1), 1] { knot(V3(s * 0.106, 0.950, -0.040), 0.042, away: V3(s * 0.9, 0.35, 0)) }
        case .lowBuns: for s in [Float(-1), 1] { knot(V3(s * 0.112, 0.812, -0.040), 0.034, away: V3(s, -0.2, 0)) }
        case .halfTail: tail(V3(0, 0.965, -0.110), [V3(0, 0.984, -0.142), V3(0, 0.930, -0.172)], 0.17, group: 5, slim: 0.70)
        case .halfBun: knot(V3(0, 1.008, -0.052), 0.038, away: V3(0, 1, -0.2)); tuft(V3(0, 1.030, -0.055))
        case .halfTwins: for s in [Float(-1), 1] { tail(V3(s * 0.078, 0.968, -0.036), [V3(s * 0.110, 0.986, -0.044), V3(s * 0.140, 0.930, -0.046)], 0.16, group: s < 0 ? 4 : 6, slim: 0.62) }
        case .ribbon, .twist: halfRibbon(bow: tie == .ribbon)
        case .crown:
            let c = Body.skull
            braid((0...10).map { let a = mix(-1.75, 1.75, Float($0) / 10); return V3(sin(a) * 0.1040, 0.930 + 0.030 * cos(a), c.z + cos(a) * (skullFront - 0.024)) }, group: 0, 0.0170, end: false)
        }
    }

    // MARK: Fringe

    /// Draws the chosen fringe. False when the cut keeps its own.
    @discardableResult func fringe() -> Bool {
        var kind = style.fringe
        if kind == .original { if style.hair.designed { ownFringe(); return false }; kind = style.hair.ownFringe }
        typealias Lock = ([(Float, Float)], Float, Float)
        func both(_ l: [Lock]) -> [Lock] { l + l.map { ($0.0.map { (-$0.0, $0.1) }, $0.1, $0.2 + 0.001) } }
        switch kind {
        case .original: break
        case .blunt, .short:
            let end: Float = kind == .blunt ? 866 : 902
            cutFringe((0..<11).map { i in let x = -90 + Float(i) * 18; return ([(x * 0.34, 976), (x * 0.78, 944), (x * 0.95, end + 34), (x, end - abs(x) * 0.05 + Float(i * 3 % 4) * 1.2)], 0.0142, i % 2 == 0 ? 0.001 : 0.004) }, blunt: true)
            if kind == .short { cutFringe(both([([(30, 974), (74, 940), (92, 896), (97, 842)], 0.015, 0.000)])) }
        case .wispy:
            cutFringe(both([([(30, 972), (74, 936), (92, 895), (96, 838)], 0.017, 0.000), ([(26, 974), (60, 942), (72, 902), (70, 852)], 0.012, 0.003)]) + (0..<7).map { i in
                let x = -51 + Float(i) * 17; return ([(x * 0.4, 976), (x * 0.8, 946), (x, 908), (x + Float(i * 5 % 7) - 3, 862 + Float(i * 5 % 7) * 4)], 0.0092, Float(i % 3) * 0.0025 + 0.003) })
        case .curtain:
            cutFringe(both([([(5, 981), (42, 958), (78, 912), (97, 826)], 0.018, 0.000), ([(4, 982), (30, 958), (64, 914), (88, 836)], 0.017, 0.004), ([(3, 982), (18, 960), (42, 922), (70, 868)], 0.013, 0.007)]))
        case .side:
            cutFringe([([(-34, 976), (14, 958), (68, 922), (96, 838)], 0.021, 0.000), ([(-35, 976), (0, 954), (48, 915), (86, 858)], 0.020, 0.003), ([(-36, 976), (-16, 950), (20, 914), (62, 868)], 0.018, 0.006),
                       ([(-36, 975), (-30, 946), (-10, 912), (26, 872)], 0.015, 0.008), ([(-38, 975), (-66, 940), (-88, 898), (-96, 838)], 0.018, 0.000), ([(-37, 975), (-54, 944), (-68, 906), (-72, 862)], 0.014, 0.003), ([(-37, 975), (-43, 944), (-44, 910), (-34, 876)], 0.012, 0.005)])
        case .back where style.hair == .swept: sweptUp()
        case .back:
            // Drawn up from the hairline and over the top.
            for i in 0..<11 {
                let a = (Float(i) / 10 - 0.5) * 2.5, x = sin(a), z = cos(a), c = Body.skull
                lock([V3(x * 0.088, 0.926 - 0.040 * abs(x), c.z + z * 0.092), V3(x * 0.101, 0.948, c.z + z * (skullFront - 0.018)), V3(x * 0.086, 0.976, c.z + z * skullFront * 0.68), V3(x * 0.040, 1.000, c.z - 0.010)],
                     [(0.012, 0.004), (0.017, 0.006), (0.017, 0.005), (0.0005, 0.0005)], dark: i % 2 == 0 ? 0 : 0.16)
            }
        }
        return true
    }

    // MARK: Loose hair

    private func looseHair() {
        let h = style.hair, end = h.tip, full = h.full
        if h.designed { designedLengths(); return }
        texture = h.wave; defer { texture = (0, 0) }
        func uneven(_ i: Int, _ k: Int) -> Float { Float((i * 5 + k * 3) % 7) / 7 - 0.5 }
        if end > 0.72 || h == .lob || h == .wild {
            // Short: rounded over the back of the head, tips tucked in or flicked out.
            let turnIn: Float = h == .neatBob || h == .rounded ? 0.106 : h == .lob ? 0.120 : 0.118
            if h.cropped {
                curtain(17, bottom: 0.824, reach: (0.101, 0.074), jag: 0.030, wide: 0.019, around: 1.10, seed: 3, flat: 0.92)
                // Tousled on top: short locks from the crown, their ends lifting off.
                let c = Body.skull
                for row in 0..<2 { for i in 0..<13 where !(row == 0 && cos(Float(i) / 13 * 2 * .pi) > 0.45) {
                    let a = (Float(i) + Float(row) * 0.5) / 13 * 2 * .pi, u = Float((i * 7 + row * 3) % 5) / 5, x = sin(a), z = cos(a), low: Float = row == 0 ? 0.892 + 0.022 * u : 0.948 + 0.014 * u, r: Float = row == 0 ? 0.112 : 0.098
                    lock([V3(x * 0.018, 0.996 + 0.008 * u, c.z - 0.016 + z * 0.018), V3(x * 0.066, 0.990 + 0.010 * u, c.z + z * 0.062), V3(x * r * 0.97, mix(low, 0.985, 0.50), c.z + z * r * 0.94), V3(x * (r + 0.004), low, c.z + z * r)], [(0.006, 0.004), (0.018, 0.007), (0.017, 0.008), (0.0005, 0.0005)], dark: i % 3 == 0 ? 0.12 : 0)
                } }
            } else {
            curtain(8, bottom: end + 0.016, reach: (0.110 * full, 0.100 * full), jag: h.jag, wide: 0.034, dark: 0.9, around: 1.0, flat: 0.96)
            // Very short cuts lie in two rows, so the back of the head stays round.
            if end > 0.78 { curtain(10, bottom: end + 0.004, reach: (0.119 * full, 0.104 * full), jag: h.jag, wide: 0.030, around: 1.22, seed: 3, flat: 0.98) } else { curtain(12, bottom: end, reach: (0.123 * full, turnIn * full), jag: h.jag, wide: 0.030, around: 1.22, seed: 1, flat: 0.98) }
            }
            if h == .curls || h == .wild { curtain(9, bottom: end + 0.050, reach: (0.127 * full, 0.130 * full), jag: h.jag + 0.020, wide: 0.028, around: 1.18, seed: 2, flat: 0.96) }
        } else {
            mane(end)
            if h == .layered || h == .waves || h == .mullet || h == .wolf { curtain(9, bottom: 0.740, reach: (0.126 * full, 0.134 * full), jag: 0.060, wide: 0.027, around: 1.15, seed: 2, flat: 1.0) }
        }
        let front = h == .mullet ? 0.800 : h == .wolf ? 0.730 : max(end, h == .curls ? 0.735 : 0.560)
        for s in [Float(-1), 1] {
            let j = h.jag * (s < 0 ? 0.2 : -0.2)
            if h.cropped {
                // Short at the sides, so the ear shows, with a small sideburn.
                lock([V3(s * 0.064, 0.956, 0.026), V3(s * 0.099, 0.918, 0.034), V3(s * 0.095, 0.880, 0.030), V3(s * 0.088, 0.846, 0.028)], [(0.008, 0.005), (0.014, 0.008), (0.009, 0.006), (0.0005, 0.0005)])
                lock([V3(s * 0.068, 0.956, -0.004), V3(s * 0.108, 0.920, -0.012), V3(s * 0.106, 0.888, -0.016), V3(s * 0.102, 0.868, -0.014)], [(0.008, 0.005), (0.017, 0.009), (0.013, 0.008), (0.0005, 0.0005)], dark: 0.08)
                continue
            }
            if h == .pixie {
                lock([V3(s * 0.064, 0.956, 0.026), V3(s * 0.101, 0.912, 0.030), V3(s * 0.102, 0.872, 0.022), V3(s * 0.095, 0.832 + j, 0.026)], [(0.008, 0.005), (0.016, 0.009), (0.013, 0.008), (0.0005, 0.0005)])
                lock([V3(s * 0.070, 0.950, -0.010), V3(s * 0.112, 0.905, -0.022), V3(s * 0.117, 0.862, -0.030), V3(s * 0.114, 0.818 - j, -0.036)], [(0.008, 0.005), (0.018, 0.010), (0.016, 0.010), (0.0005, 0.0005)], dark: 0.08)
                continue
            }
            if h == .hime {
                // Cheek-length sidelocks, cut straight.
                lock([V3(s * 0.064, 0.956, 0.036), V3(s * 0.098, 0.912, 0.046), V3(s * 0.101, 0.850, 0.040), V3(s * 0.099, 0.800, 0.044), V3(s * 0.098, 0.782, 0.046)], [(0.008, 0.005), (0.018, 0.009), (0.019, 0.009), (0.019, 0.008), (0.018, 0.005)], blunt: true)
            }
            if front > 0.68 {
                let tuck: Float = h == .neatBob || h == .rounded ? 0.088 : 0.098
                lock([V3(s * 0.064, 0.956, 0.020), V3(s * 0.101 * full, 0.910, 0.024), V3(s * 0.108 * full, 0.850, 0.016), V3(s * 0.108 * full, mix(0.850, front, 0.6), 0.018), V3(s * tuck * full, front + j, 0.032)], [(0.008, 0.005), (0.019, 0.010), (0.021, 0.012), (0.018, 0.011), (0.0005, 0.0005)], dark: 0.12)
                lock([V3(s * 0.062, 0.958, 0.030), V3(s * 0.098 * full, 0.912, 0.042), V3(s * 0.100 * full, 0.850, 0.034), V3(s * 0.099 * full, mix(0.850, front, 0.6), 0.038), V3(s * (tuck - 0.008) * full, front + 0.012 - j, 0.050)], [(0.008, 0.005), (0.016, 0.009), (0.016, 0.010), (0.013, 0.009), (0.0005, 0.0005)])
            } else {
                // In front of the shoulder, clear of the cheek.
                lock([V3(s * 0.064, 0.956, 0.022), V3(s * 0.100, 0.910, 0.030), V3(s * 0.101, 0.845, 0.022), V3(s * 0.106, 0.770, 0.040), V3(s * 0.106, 0.715, 0.074), V3(s * 0.102, mix(0.715, front, 0.6), 0.098), V3(s * 0.094, front + j, 0.104)],
                     [(0.008, 0.005), (0.018, 0.009), (0.017, 0.010), (0.018, 0.011), (0.017, 0.010), (0.014, 0.009), (0.0005, 0.0005)], dark: 0.25)
                lock([V3(s * 0.062, 0.958, 0.030), V3(s * 0.098, 0.912, 0.040), V3(s * 0.097, 0.845, 0.032), V3(s * 0.096, 0.770, 0.052), V3(s * 0.092, 0.715, 0.086), V3(s * 0.084, mix(0.715, front, 0.6) + 0.02, 0.106), V3(s * 0.074, front + 0.040 - j, 0.110)],
                     [(0.008, 0.005), (0.015, 0.009), (0.013, 0.009), (0.014, 0.010), (0.013, 0.009), (0.010, 0.008), (0.0005, 0.0005)])
            }
            // Behind the ear, joining front to back.
            let side = max(end, h == .mullet || h == .wolf ? 0.700 : 0.600), over = side < 0.68
            lock([V3(s * 0.074, 0.946, -0.030), V3(s * 0.114 * full, 0.895, -0.036), V3(s * 0.121 * full, 0.835, -0.036), V3(s * (over ? 0.136 : 0.121) * full, mix(0.835, side, 0.6), -0.040), V3(s * (over ? 0.150 : 0.108) * full, side + j, over ? -0.056 : -0.030)],
                 [(0.010, 0.006), (0.021, 0.011), (0.024, 0.013), (0.020, 0.012), (0.0005, 0.0005)], dark: 0.08)
        }
        if h == .wolf {
            // Short layers over long ones, their ends flicking out.
            for s in [Float(-1), 1] {
                for (k, y) in [Float(0.826), 0.784, 0.738].enumerated() {
                    let z: Float = [-0.034, 0.004, -0.028][k], out: Float = [0.146, 0.132, 0.150][k] + (s > 0 ? 0.004 : 0)
                    lock([V3(s * 0.066, 0.950, z), V3(s * 0.108, 0.905, z - 0.002), V3(s * 0.122, mix(0.905, y, 0.55), z - 0.006), V3(s * 0.122, y + 0.022, z - 0.010), V3(s * out, y, z - 0.018)], [(0.008, 0.005), (0.018, 0.009), (0.020, 0.011), (0.013, 0.008), (0.0005, 0.0005)], dark: k == 1 ? 0.10 : 0)
                }
            }
        }
        if h == .wild {
            // Ends that stick out round the sides and back.
            for i in 0..<15 {
                let a = Float(i) * 2.4 + 0.7, y = 0.962 - Float(i % 5) * 0.030, r = sqrt(max(0.05, 1 - powf((y - 0.875) / 0.135, 2))), out: Float = 0.052 + Float(i % 4) * 0.007
                let z = -0.4 * abs(cos(a)) - 0.15, d = normalize(V3(sin(a), 0, z)), p = V3(d.x * 0.108 * r, y, -0.008 + d.z * 0.115 * r)
                lock([p * V3(0.6, 1, 0.6) + V3(0, 0.004, 0), p + V3(0, 0.004, 0), p + d * out * 0.5 - V3(0, 0.010, 0), p + d * out - V3(0, 0.030 - Float(i % 3) * 0.014, 0)], [(0.008, 0.005), (0.015, 0.007), (0.010, 0.005), (0.0005, 0.0005)])
            }
        }
        looseSides(end > 0.75 ? 850 : 806)
        for x in [Float(-70), -35, 0, 35, 70] { mark([(x * 0.6, 960), (x, 900), (x * 1.05, 838)], from: .back) }
    }
    /// Long hair down her back, lying outside her clothes from the shoulders on.
    func mane(_ end: Float) {
        for layer in 0..<2 {
            let count = layer == 0 ? 8 : 13, k: Float = layer == 0 ? 0.93 : 1
            for i in 0..<count {
                let a = 1.14 * (2 * Float(i) / Float(count - 1) - 1), x = sin(a), z = -cos(a), j = (Float((i * 5 + layer * 3) % 7) / 7 - 0.5) * style.hair.jag, tip = end + j + 0.030 * abs(x) + (layer == 0 ? 0.02 : 0)
                let deep: Float = layer == 0 ? 0.012 : 0
                lock([V3(x * 0.050, 0.964, z * 0.055 - 0.008), V3(x * 0.103 * k, 0.916, z * 0.108 * k - 0.008), V3(x * 0.121 * k, 0.840, z * 0.118 * k - 0.006), V3(x * 0.124 * k, 0.750, z * 0.120 * k - 0.006),
                      V3(x * 0.138, 0.670, -0.104 + z * 0.042 + deep), V3(x * 0.142, mix(0.670, tip, 0.6), -0.106 + z * 0.046 + deep), V3(x * 0.136, tip, -0.104 + z * 0.044 + deep)],
                     [(0.008, 0.005), (0.026, 0.009), (0.030, 0.012), (0.028, 0.012), (0.026, 0.011), (0.020, 0.010), style.hair == .hime ? (0.015, 0.004) : (0.0005, 0.0005)], dark: layer == 0 ? 0.9 : max(0, j / max(0.001, style.hair.jag)) * 0.3, blunt: style.hair == .hime)
            }
        }
    }

    // MARK: Ties

    private var band: V3 { style.extraColour == .wine ? rgb(74, 58, 54) : tint.extra }
    /// A tail from a tie, through two points as it leaves her head, then hanging `long` below them.
    private func tail(_ knot: V3, _ bend: [V3], _ long: Float, group: Int, slim: Float = 1, forward: Bool = false) {
        swings = group; texture = style.hair.wave; defer { swings = nil; texture = (0, 0) }
        let b = bend[1], side: Float = b.x == 0 ? 0 : b.x < 0 ? -1 : 1
        let end = b.y - long
        for (i, o) in [(Float(0), Float(-0.6)), (-0.85, 0.1), (0.85, 0.0), (-0.40, 0.75), (0.45, 0.70), (0, 0.25)].enumerated() {
            let off = V3(o.0, 0, o.1) * 0.019 * slim, last = end + Float(i * 5 % 7) / 7 * 0.055, middle = mix(b.y, last, 0.5)
            // Below the shoulders it lies on her front or back.
            let lie: Float = forward ? max(b.z, 0.094) : side == 0 ? min(b.z, -0.146) : b.z
            let x = b.x + side * (forward ? -0.012 : 0.012)
            lock([knot, bend[0] + off * 0.8, b + off * 1.15, V3(x, middle, mix(b.z, lie, 0.8)) + off * 1.25, V3(x - side * 0.006, last, lie) + off * 0.6],
                 [(0.010 * slim, 0.009 * slim), (0.019 * slim, 0.013 * slim), (0.024 * slim, 0.015 * slim), (0.021 * slim, 0.013 * slim), (0.0005, 0.0005)], dark: i == 0 ? 0.55 : Float(i % 3) * 0.10)
        }
        let p = place(knot), d = normalize(bend[0] - knot)
        attach(ball(p + d * 0.004, V3(0.019, 0.019, 0.019) * (0.72 + 0.28 * slim), color: band), to: head, hairMaterial, line)
    }
    /// Where a lock would put a point, since hair is drawn narrower below the crown.
    private func place(_ p: V3) -> V3 { V3(p.x * (1 - 0.17 * smooth(0.96, 0.87, p.y)), p.y, p.z) }
    /// Plump crossings, one from each side in turn, thinning toward the tie.
    private func braid(_ path: [V3], group: Int, _ wide: Float, end: Bool = true) {
        let path = path.map(place), n = max(6, Int(zip(path, path.dropFirst()).reduce(Float(0)) { $0 + length($1.1 - $1.0) } / (wide * 0.62)))
        for k in 0..<n {
            let t = (Float(k) + 0.5) / Float(n), p = curve(path, t), d = normalize(curve(path, min(1, t + 0.03)) - curve(path, max(0, t - 0.03)))
            let mid = Body.skull, out = normalize(V3(p.x - mid.x, end ? 0 : 0.35 * (p.y - mid.y), p.z - mid.z) + V3(0, 0, end ? 0.02 : 0)), side = normalize(cross(d, out)), s: Float = k % 2 == 0 ? 1 : -1, w = wide * (end ? 1 - 0.30 * t : 1)
            let m = strand([p + side * s * w * 0.95 - d * w * 0.80, p + side * s * w * 0.50 + out * w * 0.25, p - side * s * w * 0.35 + d * w * 0.75], [(w * 0.36, w * 0.34), (w * 0.78, w * 0.66), (w * 0.28, w * 0.28)], color: tint.hair * (k % 2 == 0 ? 1 : 0.95), steps: 12, segments: 14) { _ in out }.swinging { _ in Float(group) }
            attach(m, to: head, hairMaterial, hairLine)
        }
        guard end else { return }
        let p = path.last!, d = normalize(p - path[path.count - 2])
        attach(ball(p, V3(wide * 0.62, wide * 0.50, wide * 0.62), color: band).swinging { _ in Float(group) }, to: head, hairMaterial, hairLine)
        for s in [Float(-1), 0, 1] {
            attach(strand([p, p + d * 0.016 + V3(s * 0.006, 0, 0), p + d * 0.036 + V3(s * 0.007, 0, 0)], [(wide * 0.30, wide * 0.28), (wide * 0.42, wide * 0.36), (0.0005, 0.0005)], color: tint.hair, tip: tint.light, steps: 14, segments: 14) { _ in V3(0, 0, 1) }.swinging { _ in Float(group) }, to: head, hairMaterial, hairLine)
        }
    }
    /// Hair wound into a bun that sits out along `away`.
    private func knot(_ c: V3, _ r: Float, away: V3) {
        let c = place(c), axis = normalize(away), u = normalize(cross(axis, abs(axis.y) > 0.8 ? V3(0, 0, 1) : V3(0, 1, 0))), v = cross(axis, u)
        attach(ball(c, V3(r, r * 0.96, r), color: tint.hair), to: head, hairMaterial, line)
        for k in 0..<7 {
            let turn = Float(k) / 7 * 2 * .pi
            let path = (0...8).map { i -> V3 in
                let t = Float(i) / 8, tilt = mix(0.25, 1.5, t), a = turn + t * 1.9
                return c + (axis * cos(tilt) + (u * cos(a) + v * sin(a)) * sin(tilt)) * r * V3(1.015, 0.98, 1.015)
            }
            attach(strand(path, [(0.0003, 0.0003), (0.0013, 0.0006), (0.0011, 0.0006), (0.0003, 0.0003)], color: dark * 0.72, steps: 20, segments: 6) { $0 - c }, to: head, hairMaterial, nil)
        }
        let foot = c - axis * r * 0.80
        attach(strand((0...16).map { let a = Float($0) / 16 * 2 * .pi; return foot + (u * cos(a) + v * sin(a)) * r * 0.62 }, [(0.0048, 0.0040), (0.0048, 0.0040)], color: band, steps: 40, segments: 10) { $0 - foot }, to: head, hairMaterial, line)
    }
    /// Ends sticking out of a bun.
    private func tuft(_ p: V3) {
        for s in [Float(-1), 1] { lock([p, p + V3(s * 0.022, 0.016, -0.004), p + V3(s * 0.044, 0.018, -0.010), p + V3(s * 0.060, 0.006, -0.016)], [(0.005, 0.004), (0.007, 0.005), (0.005, 0.004), (0.0005, 0.0005)]) }
    }
    /// Fine strands that have worked loose.
    private func wisps() {
        for s in [Float(-1), 1] {
            let w: Float = s < 0 ? 0 : 0.012
            hairs([([V3(s * 0.100, 0.905, 0.020), V3(s * 0.126, 0.880, 0.022), V3(s * 0.138, 0.846 + w, 0.020), V3(s * 0.134, 0.806 + w, 0.016)], 0.0020),
                   ([V3(s * 0.104, 0.860, -0.030), V3(s * 0.126, 0.830, -0.034), V3(s * 0.140, 0.806 - w, -0.040), V3(s * 0.158, 0.796 - w, -0.050)], 0.0022)])
            if style.gathered {
                lock([V3(s * 0.050, 0.850, -0.070), V3(s * 0.058, 0.815, -0.076), V3(s * 0.064, 0.785, -0.074), V3(s * 0.078, 0.752 + w, -0.080)], [(0.005, 0.004), (0.008, 0.005), (0.006, 0.004), (0.0005, 0.0005)], dark: 0.15)
            }
        }
    }
    /// Two strands drawn round to the back and tied with a bow.
    private func halfRibbon(bow: Bool) {
        for s in [Float(-1), 1] {
            for (y, lift) in [(Float(0.918), Float(0.006)), (0.904, 0.003)] {
                lock((0...6).map { let a = mix(1.05, 3.10, Float($0) / 6), r = sqrt(1 - powf((y - 0.875) / 0.135, 2)); return V3(s * sin(a) * (0.116 + lift) * r / (1 - 0.17 * smooth(0.96, 0.87, y)), y - 0.012 * sin(a * 1.4 - 1.4), -0.008 + cos(a) * (0.124 + lift) * r) }, [(0.005, 0.004), (0.011, 0.007), (0.011, 0.007), (0.009, 0.006), (0.005, 0.004)])
            }
            if !bow { if s > 0 { attach(ball(V3(0, 0.908, -0.136), V3(0.016, 0.013, 0.009), color: band), to: head, hairMaterial, line) }; continue }
            let c = V3(0, 0.908, -0.142), color = tint.extra
            attach(strand([c, c + V3(s * 0.026, 0.012, -0.006), c + V3(s * 0.058, 0.012, 0.004)], [(0.007, 0.007), (0.022, 0.011), (0.027, 0.005)], color: color, steps: 18, segments: 18) { _ in V3(0, 0, -1) }, to: head, hairMaterial, line)
            attach(strand([c, c + V3(s * 0.014, -0.034, -0.006), c + V3(s * 0.026, -0.076, -0.004)], [(0.006, 0.004), (0.010, 0.0035), (0.013, 0.003)], color: color * 0.88, steps: 16, segments: 14) { _ in V3(0, 0, -1) }.swinging { _ in 5 }, to: head, hairMaterial, hairLine)
            if s > 0 { attach(ball(c + V3(0, 0, -0.005), V3(0.011, 0.012, 0.010), color: color * 0.9), to: head, hairMaterial, line) }
        }
    }
}
