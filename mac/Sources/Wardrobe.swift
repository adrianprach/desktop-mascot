import Foundation
import SceneKit

/// Tops. The first five keep the names of the characters they came with, so saved presets still open.
enum Top: String, Choice {
    case sailor = "original", blazer, cardigan = "buns", scarf = "bob", vest = "ponytail"
    case tee, jersey, shirt, sweater, hoodie, bomber, track, duffle, trench, pinafore
    case slipped, officer, caped, longcoat, suit
    var label: String {
        switch self {
        case .sailor: "Sailor, Ribbon"
        case .blazer: "Blazer and Hoodie"
        case .cardigan: "Cardigan"
        case .scarf: "Sailor, Neckerchief"
        case .vest: "Sweater Vest"
        case .tee: "T-Shirt"
        case .jersey: "Long Sleeves"
        case .shirt: "Shirt and Ribbon"
        case .sweater: "Roll-Neck Sweater"
        case .hoodie: "Hoodie"
        case .bomber: "Bomber Jacket"
        case .track: "Track Jacket"
        case .duffle: "Duffle Coat"
        case .trench: "Trench Coat"
        case .pinafore: "Pinafore Dress"
        case .slipped: "Blazer and Slipping Coat"
        case .officer: "Officer Coat"
        case .caped: "Uniform and Cape"
        case .longcoat: "Long Open Coat"
        case .suit: "Suit and Tie"
        }
    }
    /// Hangs over the skirt instead of ending at the waist.
    var longTop: Bool { self != .sailor && self != .scarf }
    var coat: Bool { self == .duffle || self == .trench || self == .pinafore || open }
    /// Coats that open below the waist (see `Coats.swift`), and how long those are.
    var open: Bool { length != nil }
    var length: Float? { switch self { case .slipped: 0.80; case .officer: 0.56; case .caped: 0.60; case .longcoat: 0.95; default: nil } }
    var shortSleeves: Bool { self == .tee || self == .shirt }
    var puff: Float {
        switch self {
        case .cardigan, .hoodie: 1.10
        case .bomber, .sweater, .duffle: 1.16
        case .vest, .track, .trench, .pinafore, .slipped, .officer, .caped, .longcoat, .suit: 1.06
        default: 1
        }
    }
    /// Its colour as designed.
    var cloth: V3 {
        switch self {
        case .sailor: rgb(51, 52, 57)
        case .blazer: rgb(52, 54, 61)
        case .cardigan: rgb(142, 132, 123)
        case .scarf: rgb(55, 57, 63)
        case .vest: rgb(124, 117, 109)
        case .tee: rgb(74, 76, 82)
        case .jersey, .shirt, .pinafore: rgb(220, 215, 206)
        case .sweater: rgb(186, 164, 136)
        case .hoodie: rgb(134, 134, 138)
        case .bomber: rgb(92, 98, 70)
        case .track: rgb(54, 68, 112)
        case .duffle: rgb(158, 114, 74)
        case .trench: rgb(186, 160, 122)
        case .slipped: rgb(66, 59, 55)
        case .officer: rgb(44, 54, 78)
        case .caped: rgb(42, 40, 46)
        case .longcoat: rgb(70, 67, 58)
        case .suit: rgb(55, 57, 63)
        }
    }
    var cuff: V3 {
        switch self {
        case .sailor: rgb(40, 40, 45)
        case .blazer: rgb(98, 95, 94)
        case .cardigan: rgb(130, 120, 112)
        case .scarf: rgb(46, 47, 53)
        case .vest: rgb(196, 190, 181)
        case .suit: cloth
        default: cloth * 0.86
        }
    }
    /// Half-width, front and back depth at each height. Below the waist, heights are drawn closer together (see `Body.hem`).
    var rows: [(Float, Float, Float, Float)] {
        guard self == .officer else { return shape }
        // Close rows for the pale band round the hem (see `openCoat`).
        let a = shape[1], b = shape[2]
        let hem: [(Float, Float, Float, Float)] = ([0.2165, 0.2175, 0.2265, 0.2275] as [Float]).map { y in
            let t: Float = (y - a.0) / (b.0 - a.0)
            return (y, mix(a.1, b.1, t), mix(a.2, b.2, t), mix(a.3, b.3, t))
        }
        return [shape[0], a] + hem + Array(shape.dropFirst(2))
    }
    var shape: [(Float, Float, Float, Float)] {
        let shoulders: [(Float, Float, Float, Float)] = [(0.70, 0.088, 0.057, 0.076), (0.722, 0.063, 0.043, 0.062), (0.735, 0.032, 0.032, 0.042)]
        let chest: [(Float, Float, Float, Float)] = [(0.53, 0.111, 0.104, 0.102), (0.59, 0.101, 0.096, 0.094), (0.63, 0.099, 0.084, 0.092), (0.67, 0.096, 0.071, 0.086)] + shoulders
        /// Straight down to a plain hem.
        func plain(_ y: Float, _ w: Float) -> [(Float, Float, Float, Float)] { [(y, w - 0.004, w - 0.014, w - 0.014), (y + 0.004, w, w - 0.010, w - 0.010), (0.47, mix(0.120, w, 0.3), 0.114, 0.113)] + chest }
        /// Gathered into a band.
        func gathered(_ y: Float, _ w: Float) -> [(Float, Float, Float, Float)] { [(y, w - 0.010, w - 0.021, w - 0.021), (y + 0.004, w - 0.006, w - 0.017, w - 0.017), (y + 0.034, w - 0.006, w - 0.017, w - 0.017), (y + 0.048, w, w - 0.011, w - 0.011), (0.48, w - 0.008, w - 0.018, w - 0.018)] + chest }
        switch self {
        case .sailor, .scarf: return Body.sailorShape
        case .blazer: return [(0.403, 0.130, 0.119, 0.119), (0.408, 0.134, 0.123, 0.123), (0.46, 0.121, 0.112, 0.112), (0.52, 0.104, 0.099, 0.097), (0.59, 0.097, 0.092, 0.090), (0.63, 0.096, 0.082, 0.089), (0.67, 0.095, 0.070, 0.083)] + shoulders
        case .suit: return [(0.403, 0.129, 0.118, 0.118), (0.408, 0.133, 0.122, 0.122), (0.46, 0.121, 0.112, 0.112), (0.52, 0.106, 0.100, 0.098), (0.59, 0.100, 0.094, 0.092), (0.63, 0.099, 0.083, 0.090), (0.67, 0.098, 0.071, 0.084), (0.70, 0.092, 0.058, 0.076), (0.722, 0.067, 0.043, 0.062), (0.735, 0.032, 0.032, 0.042)]
        case .cardigan: return [(0.366, 0.128, 0.117, 0.117), (0.370, 0.132, 0.121, 0.121), (0.402, 0.132, 0.121, 0.121), (0.414, 0.138, 0.127, 0.127), (0.47, 0.129, 0.119, 0.119), (0.53, 0.112, 0.105, 0.103), (0.59, 0.102, 0.096, 0.094), (0.63, 0.099, 0.084, 0.093), (0.67, 0.096, 0.071, 0.086)] + shoulders
        case .vest: return [(0.386, 0.127, 0.116, 0.116), (0.390, 0.131, 0.120, 0.120), (0.420, 0.129, 0.118, 0.118), (0.432, 0.134, 0.123, 0.123), (0.48, 0.124, 0.115, 0.115), (0.53, 0.109, 0.103, 0.101), (0.59, 0.100, 0.095, 0.093), (0.63, 0.098, 0.083, 0.091), (0.67, 0.096, 0.070, 0.085)] + shoulders
        case .tee, .jersey: return plain(0.390, 0.132).dropLast(2) + [(0.717, 0.066, 0.046, 0.064), (0.7245, 0.047, 0.040, 0.050)]   // a low crew neck
        case .shirt: return plain(0.410, 0.129)
        case .pinafore: return [(0.196, 0.152, 0.140, 0.140), (0.201, 0.156, 0.144, 0.144), (0.33, 0.141, 0.130, 0.130), (0.42, 0.126, 0.117, 0.117), (0.48, 0.113, 0.106, 0.105), (0.53, 0.104, 0.098, 0.096)] + chest.dropFirst()
        case .sweater: return gathered(0.385, 0.139)
        case .hoodie: return gathered(0.370, 0.140)
        case .bomber: return gathered(0.400, 0.142)
        case .track: return gathered(0.392, 0.136)
        case .duffle, .trench, .slipped, .officer, .caped, .longcoat: return [(0.196, 0.148, 0.136, 0.136), (0.201, 0.152, 0.140, 0.140), (0.33, 0.143, 0.132, 0.132), (0.42, 0.133, 0.123, 0.123), (0.48, 0.121, 0.113, 0.112)] + chest
        }
    }
}
enum Bottom: String, Choice { case skirt, trousers, shorts
    var label: String { self == .skirt ? "Pleated Skirt" : rawValue.capitalized }
}
enum Pattern: String, Choice {
    case plain, stripes, plaid, check, dots, camo, quilted, pinstripes
    /// Between two pinstripes: 48 go round a top, so they meet at the back.
    static let pin: Float = 0.11 * 2 * .pi / 48
    /// Fine upright lines need more points round the cloth than other patterns.
    func round(_ usual: Int, _ fine: Int) -> Int { self == .pinstripes ? fine : usual }
    /// The colour of a point of cloth: `u` runs round it and `v` up it, in body heights.
    func on(_ base: V3, _ u: Float, _ v: Float) -> V3 {
        func wrap(_ x: Float, _ by: Float) -> Float { let r = x / by; return r - r.rounded(.down) }
        /// 1 inside a band `wide` of the way across, with soft edges.
        func band(_ x: Float, _ by: Float, _ at: Float, _ wide: Float, _ soft: Float = 0.06) -> Float { let d = abs(wrap(x, by) - at); return 1 - smooth(wide / 2, wide / 2 + soft, min(d, 1 - d)) }
        let pale = (base.x + base.y + base.z) / 3 > 0.55, other = pale ? base * V3(0.40, 0.44, 0.58) : base + (V3(0.88, 0.85, 0.80) - base) * 0.78
        switch self {
        case .plain: return base
        case .stripes: return base + (other - base) * band(v, 0.027, 0.5, 0.38, 0.08)
        case .plaid:
            var c = base * (1 - 0.34 * band(u, 0.048, 0.5, 0.42)) * (1 - 0.34 * band(v, 0.048, 0.5, 0.42))
            c += (other - c) * 0.38 * max(band(u, 0.048, 0.02, 0.05, 0.05), band(v, 0.048, 0.02, 0.05, 0.05)); return c
        case .check: return base * (1 - 0.24 * band(u, 0.022, 0.5, 0.42, 0.10)) * (1 - 0.24 * band(v, 0.022, 0.5, 0.42, 0.10))
        case .pinstripes: return base + (other - base) * 0.24 * band(u, Pattern.pin, 0.5, 0.08, 0.10)
        case .dots:
            let row = (v / 0.028).rounded(.down), x = wrap(u + (row.truncatingRemainder(dividingBy: 2) == 0 ? 0 : 0.014), 0.028) - 0.5, y = wrap(v, 0.028) - 0.5
            return base + (other - base) * (1 - smooth(0.18, 0.28, sqrt(x * x + y * y)))
        case .camo:
            let a = sin(u * 62 + 1.7 * sin(v * 71)) + sin(v * 88 + 1.4 * sin(u * 53 + 1)), b = sin(u * 77 - 2 + 1.5 * sin(v * 49 + 2)) + sin(v * 64 + 1.8 * sin(u * 85))
            return a > 0.7 ? base * 0.58 : b > 0.75 ? base * V3(1.34, 1.24, 1.06) : a < -1.1 ? base * V3(0.86, 0.74, 0.62) : base
        case .quilted: return base * (1 - 0.36 * max(band(u + v, 0.034, 0.5, 0.05, 0.09), band(u - v, 0.034, 0.5, 0.05, 0.09)))
        }
    }
}
enum Headwear: String, Choice { case none, beanie, cap, beret, witch, headband, bow, clip
    var label: String { self == .witch ? "Witch Hat" : self == .clip ? "Clips and Ribbon" : rawValue.capitalized }
    /// How far it stands above her hair, so speech bubbles clear it.
    var tall: CGFloat { switch self { case .beanie: 0.07; case .witch: 0.21; case .beret, .bow: 0.045; case .cap: 0.025; default: 0 } }
}

extension Body {
    private var fabricShade: V3 { tint.cloth * 0.62 }

    // MARK: Tops

    func dressNew() {
        let cloth = tint.cloth, dark = fabricShade
        switch style.top {
        case .tee, .jersey:
            shell(cloth); neckBand(cloth * 0.84)
            ink([(-70, 640), (-60, 600), (-62, 560)], 0.0010, dark); ink([(74, 630), (62, 590), (66, 540)], 0.0010, dark); ink([(30, 470), (44, 440), (46, 410)], 0.0009, dark)
            for front in [true, false] { ink([(-140, 403), (0, 399), (140, 403)], 0.0006, dark, front: front) }
        case .shirt:
            shell(cloth); shirtCollar(simd_min(cloth * 1.03, V3(repeating: 0.95)))
            ink([(6, 676), (6, 540), (7, 412)], 0.0007, dark)
            for y in [Float(600), 548, 496, 444] { button(0, y, 0.0040, cloth * 0.72) }
            patch([(48, 624), (49, 586)], [(76, 624), (76, 588)], 0.0024, cloth * 0.98, border: 0.8)
            bowTie(Body.red * 1.08)
        case .sweater:
            shell(cloth); ribs(424, 390, dark)
            attach(shaded(stack([(0.712, 0.050, 0.050, 0.054), (0.726, 0.043, 0.045, 0.049), (0.742, 0.036, 0.039, 0.043), (0.752, 0.0385, 0.041, 0.045), (0.757, 0.034, 0.037, 0.041), (0.752, 0.028, 0.030, 0.033)], color: cloth * 0.96, segments: 72)) { 0.90 + 0.14 * abs(sin(atan2($0.x, $0.z) * 18)) }, to: chest, plain, line)
        case .hoodie:
            shell(cloth); hood(cloth * 0.95); ribs(410, 376, dark)
            patch([(-46, 500), (-76, 440), (-74, 418)], [(46, 500), (76, 440), (74, 418)], 0.0028, cloth * 0.95, border: 1.0)
            for s in [Float(-1), 1] {
                loose = hang(664, 590); attach(strand([on(s * 13, 676, 0.013), on(s * 15, 640, 0.010), on(s * 17, 602, 0.008)], [(0.0024, 0.0020), (0.0024, 0.0020), (0.0030, 0.0024)], color: simd_min(cloth * 1.5, V3(repeating: 0.88)), steps: 16, segments: 10) { _ in V3(0, 0, 1) }, to: chest, fabric, fabricLine); loose = nil
                ink(flip(s, [(84, 600), (92, 560), (88, 500)]), 0.0010, dark)
            }
        case .bomber:
            shell(cloth); ribs(436, 404, dark); openFront(inside: rgb(58, 58, 64), edge: cloth * 0.86, bottom: 404)
            ringCollar(cloth * 0.72)
            for s in [Float(-1), 1] { patch(flip(s, [(72, 520), (90, 470)]), flip(s, [(82, 524), (100, 474)]), 0.0026, cloth * 0.80, border: 0.7, columns: 4); ink(flip(s, [(88, 610), (96, 566), (92, 520)]), 0.0012, dark) }
            ink([(-60, 640), (0, 632), (60, 640)], 0.0008, dark, front: false); ink([(-40, 560), (0, 530), (48, 540)], 0.0014, dark, front: false)
        case .track:
            let white = rgb(218, 214, 206)
            shell(cloth); ribs(428, 396, dark); ringCollar(cloth * 0.90, tall: true)
            patch([(-3, 742), (-3, 400)], [(3, 742), (3, 400)], 0.0024, white * 0.86, border: 0.7, columns: 4)
            for s in [Float(-1), 1] {
                ink(flip(s, [(84, 520), (96, 470)]), 0.0014, white)
                patch(flip(s, [(28, 690), (62, 660), (100, 668)]), flip(s, [(28, 683), (62, 653), (100, 661)]), 0.0022, white, border: 0.5, columns: 6)
            }
            patch([(-90, 662), (0, 648), (90, 662)], [(-90, 655), (0, 641), (90, 655)], 0.0022, white, front: false, border: 0.5, columns: 6)
        case .duffle:
            shell(cloth); hood(cloth * 0.95)
            patch([(-4, 700), (-6, 480), (-8, 206)], [(9, 700), (10, 480), (12, 206)], 0.0024, cloth * 0.93, border: 0.8, columns: 6)
            for y in [Float(640), 574, 508, 430] {
                for d in [Float(5), -5] { ink([(-34, y + d), (0, y + d * 0.4), (38, y + d)], 0.0020, rgb(74, 50, 38), lift: 0.0060) }
                attach(strand([on(-14, y, 0.0085), on(0, y, 0.0095), on(14, y, 0.0085)], [(0.0022, 0.0022), (0.0044, 0.0040), (0.0022, 0.0022)], color: rgb(206, 180, 140), steps: 12, segments: 12) { _ in V3(0, 0, 1) }, to: chest, fabric, fabricLine)
            }
            coatPockets(dark)
            ink([(-84, 652), (0, 636), (84, 652)], 0.0010, dark, front: false); ink([(0, 420), (0, 206)], 0.0009, dark, front: false)
        case .trench:
            shell(cloth)
            patch([(-34, 750), (-26, 700), (-1, 640)], [(34, 750), (26, 700), (1, 640)], 0.0030, rgb(64, 60, 62))
            patch([(-20, 640), (-24, 480), (-28, 206)], [(-14, 640), (-17, 480), (-20, 206)], 0.0020, cloth * 0.90, border: 0.5, columns: 4)
            for s in [Float(-1), 1] {
                patch(flip(s, [(34, 750), (30, 700), (2, 630)]), flip(s, [(58, 738), (92, 678), (14, 612)]), 0.0054, cloth * 1.05)
                ink(flip(s, [(90, 680), (66, 684), (72, 708)]), 0.0010, lift: 0.0074)
                for y in [Float(590), 470, 400] { button(s * 30, y, 0.0056, rgb(82, 58, 44)) }
            }
            for front in [true, false] { patch([(-140, 545), (0, 541), (140, 545)], [(-140, 521), (0, 517), (140, 521)], 0.0052, cloth * 0.84, front: front, border: 1.0, columns: 6) }
            patch([(-13, 552), (-13, 510)], [(13, 552), (13, 510)], 0.0080, rgb(92, 66, 48), border: 1.0); patch([(-7, 544), (-7, 518)], [(7, 544), (7, 518)], 0.0104, cloth * 0.84, border: 0)
            coatPockets(dark)
            patch([(-90, 690), (-60, 640), (0, 626)], [(90, 690), (60, 640), (0, 626)], 0.0024, cloth * 0.97, front: false, border: 1.0); ink([(0, 480), (0, 206)], 0.0011, dark, front: false)
        case .slipped, .officer, .caped, .longcoat: dressCoat()
        case .suit: dressSuit()
        case .pinafore:
            // A bodice in the skirt's own cloth over a shirt.
            shell(tint.skirt)
            patch([(-62, 744), (-54, 700), (-42, 650)], [(62, 744), (54, 700), (42, 650)], 0.0024, cloth, border: 1.4)
            shirtCollar(simd_min(cloth * 1.03, V3(repeating: 0.95))); bowTie(Body.red * 1.08)
            for front in [true, false] { ink([(-130, 548), (0, 540), (130, 548)], 0.0012, tint.skirtDark * 0.8, front: front) }
            for x in [Float(-72), -36, 0, 36, 72] { for front in [true, false] { ink([(x * 0.80, 536), (x, 430), (x * 1.40, 208)], 0.0012, tint.skirtDark * 0.9, front: front) } }
            for front in [true, false] { ink([(-160, 232), (0, 229), (160, 232)], 0.0024, tint.edging, front: front) }
        default: break
        }
    }
    private func neckBand(_ color: V3) {
        attach(strand((0...24).map { let a = Float($0) / 24 * 2 * .pi; return V3(sin(a) * 0.0470, 0.7235 - 0.006 * cos(a), cos(a) * 0.0455 - 0.005) }, [(0.0052, 0.0034), (0.0052, 0.0034)], color: color, steps: 60, segments: 12) { V3($0.x, 0.03, $0.z) }, to: chest, plain, line)
    }
    private func ringCollar(_ color: V3, tall: Bool = false) {
        // Open at the throat unless it is zipped up.
        let up: Float = tall ? 0.752 : 0.742
        attach(shaded(stack([(0.712, 0.050, tall ? 0.050 : 0.030, 0.054), (0.726, 0.044, tall ? 0.046 : 0.026, 0.050), (up, 0.0385, tall ? 0.041 : 0.022, 0.045), (up + 0.002, 0.034, tall ? 0.036 : 0.020, 0.040), (up - 0.004, 0.026, 0.020, 0.032)], color: color, segments: 72)) { 0.92 + 0.10 * abs(sin(atan2($0.x, $0.z) * 18)) }, to: chest, plain, line)
    }
    private func openFront(inside: V3, edge: V3, bottom: Float) {
        patch([(-40, 744), (-40, 690), (-24, 575), (-26, 470), (-24, bottom)], [(40, 744), (40, 690), (24, 575), (26, 470), (24, bottom)], 0.0022, inside)
        for s in [Float(-1), 1] { patch(flip(s, [(38, 740), (38, 690), (23, 575), (25, 470), (23, bottom)]), flip(s, [(47, 740), (47, 690), (32, 575), (34, 470), (32, bottom)]), 0.0036, edge, border: 0.9, columns: 4) }
    }
    private func coatPockets(_ dark: V3) {
        for s in [Float(-1), 1] {
            patch(flip(s, [(62, 452), (64, 432)]), flip(s, [(106, 446), (108, 426)]), 0.0028, tint.cloth * 0.92, border: 0.9)
            ink(flip(s, [(65, 430), (67, 356), (84, 350), (108, 354), (110, 424)]), 0.0008, dark)
            ink(flip(s, [(86, 620), (92, 580), (84, 540)]), 0.0010, dark)
        }
    }
    private func bowTie(_ color: V3) {
        loose = hang(660, 590); defer { loose = nil }
        for s in [Float(-1), 1] {
            patch(flip(s, [(3, 686), (24, 698), (42, 700)]), flip(s, [(3, 670), (24, 654), (42, 652)]), 0.0115, color)
            patch(flip(s, [(1, 672), (10, 640), (14, 604)]), flip(s, [(9, 674), (24, 642), (30, 612)]), 0.0098, color * 0.86)
            ink(flip(s, [(8, 679), (20, 684), (30, 682)]), 0.0009, color * 0.5, lift: 0.0135)
        }
        patch([(-7, 688), (-7, 668)], [(7, 688), (7, 668)], 0.0135, color * 1.1)
    }
    /// A hood lying on her back, its edges coming round to the front.
    private func hood(_ color: V3) {
        thick = true; defer { thick = false }
        for s in [Float(-1), 1] {
            attach(strand([V3(s * 0.008, 0.676, 0.076), V3(s * 0.036, 0.702, 0.060), V3(s * 0.062, 0.730, 0.030), V3(s * 0.062, 0.738, -0.030), V3(s * 0.020, 0.730, -0.066)], [(0.006, 0.004), (0.014, 0.007), (0.018, 0.009), (0.018, 0.010), (0.014, 0.010)], color: color * 0.98, steps: 30) { V3($0.x, 0.05, $0.z + 0.01) }, to: chest, plain, line)
        }
        attach(stack([(0.618, 0.010, 0.006, 0.016), (0.630, 0.036, 0.008, 0.044), (0.660, 0.066, 0.010, 0.060), (0.690, 0.080, 0.012, 0.062), (0.716, 0.070, 0.012, 0.038), (0.732, 0.040, 0.010, 0.012)], z: -0.066, color: color, segments: 36), to: chest, plain, line)
    }

    // MARK: Trousers and shorts

    /// Pinstripes along a rounded piece, `count` of them, following its own rings so that they never break. `much` fades them by height.
    func lined(_ m: Mesh, _ segments: Int, _ count: Int, _ much: (Float) -> Float = { _ in 1 }) -> Mesh {
        var m = m
        for i in m.points.indices where i > 0 && i < m.points.count - 1 {
            let c = m.colors[i], k = Float((i - 1) % segments) / Float(segments)
            m.colors[i] = c + (Pattern.pinstripes.on(c, k * Float(count) * Pattern.pin, 0) - c) * much(m.points[i].y)
        }
        return m
    }
    func buildTrousers() {
        let cloth = tint.skirt, dark = tint.skirtDark, long = style.bottom == .trousers, print = style.bottomPattern
        func dyed(_ m: Mesh, _ x: Float, _ round: Float) -> Mesh {
            if print == .pinstripes { return x == 0 ? lined(m, 400, 40) { smooth(0.385, 0.425, $0) } : lined(m, 176, 16) }
            var m = m; for i in m.points.indices { let p = m.points[i]; m.colors[i] = print.on(m.colors[i], atan2(p.x - x, p.z) * round, p.y) }; return m }
        /// The seat's pinstripes lie where the legs' do, so they run on from one to the other.
        func seated(_ m: Mesh) -> Mesh {
            guard print == .pinstripes else { return dyed(m, 0, 0.09) }
            var m = m
            for i in m.points.indices { let p = m.points[i], x = p.x * trim(p.y), k = acos(max(-1, min(1, (x - (x < 0 ? -0.046 : 0.046)) / (man ? 0.0385 : 0.0445)))) / (2 * .pi); m.colors[i] = print.on(m.colors[i], (p.z < 0 ? 1 - k : k) * 16 * Pattern.pin, 0) }
            return m
        }
        // Loose and plain round the hips.
        let waist: [(Float, Float, Float, Float)] = style.top.longTop ? [(0.575, 0.080, 0.070, 0.070), (0.545, 0.086, 0.076, 0.076)] : [(0.605, 0.0785, 0.0735, 0.0735), (0.578, 0.0835, 0.0775, 0.0775), (0.545, 0.089, 0.081, 0.081)]
        let round: (V3) -> Float = { 1.04 - 0.14 * smooth(0.05, 0.10, abs($0.x)) }
        attach(shaded(dyed(stack([(0.488, 0.080, 0.070, 0.070), (0.490, 0.0955, 0.083, 0.083), (0.50, 0.095, 0.083, 0.083)] + waist.reversed(), color: cloth, steps: 7, segments: print.round(96, 400)), 0, 0.09), round), to: hips, plain, line)
        // The seat draws up on a chair (see `setSkirt`), so it rests on the cushion.
        attach(shaded(seated(stack([(0.372, 0.030, 0.026, 0.026), (0.380, 0.074, 0.056, 0.056), (0.400, 0.094, 0.072, 0.072), (0.45, 0.099, 0.082, 0.082), (0.498, 0.095, 0.083, 0.083)], color: cloth, steps: 7, segments: print.round(96, 400))), round), to: lining, plain, nil)
        if !style.top.longTop { attach(stack([(0.576, 0.085, 0.0795, 0.0795), (0.579, 0.0865, 0.081, 0.081), (0.603, 0.0815, 0.0765, 0.0765), (0.606, 0.079, 0.074, 0.074)], color: cloth * 1.22, segments: 64), to: hips, plain, line) }
        for i in 0..<2 {
            let s: Float = i == 0 ? -1 : 1, x = s * 0.046
            let shade: (V3) -> Float = { p in (1.05 - 0.17 * smooth(0.010, 0.040, abs(p.x - x))) * (1 + 0.05 * sin(p.y * 120 + p.z * 40) * smooth(0.06, 0.0, abs(p.y - 0.225))) }
            let upper: [(Float, Float, Float, Float)] = long ? [(0.186, 0.014, 0.014, 0.014), (0.200, 0.0320, 0.0350, 0.0350), (0.235, 0.0345, 0.0385, 0.0385)] : [(0.262, 0.034, 0.037, 0.037), (0.266, 0.0425, 0.0465, 0.0465)]
            attach(shaded(dyed(stack(upper + [(0.31, 0.0420, 0.0460, 0.0460), (0.37, 0.0450, 0.0500, 0.0500), (0.42, 0.0420, 0.0480, 0.0480), (0.462, 0.018, 0.022, 0.022)], x: x, z: -0.003, color: cloth, steps: 7, segments: print.round(56, 176)), x, 0.04), shade), to: thigh[i], plain, line)
            if long {
                attach(shaded(dyed(stack([(0.052, 0.0270, 0.0300, 0.0300), (0.055, 0.0320, 0.0360, 0.0360), (0.075, 0.0330, 0.0365, 0.0370), (0.14, 0.0325, 0.0355, 0.0375), (0.200, 0.0335, 0.0370, 0.0375), (0.235, 0.0340, 0.0375, 0.0380), (0.256, 0.024, 0.026, 0.026), (0.266, 0.010, 0.011, 0.011)], x: x, z: -0.006, color: cloth, steps: 7, segments: print.round(56, 176)), x, 0.04), shade), to: shin[i], plain, line)
                for (y, d) in [(Float(0.094), Float(1)), (0.080, -1), (0.232, 1)] { crease([V3(x - 0.018, y + 0.004 * d, 0.0255), V3(x - 0.002, y - 0.002, 0.0318), V3(x + 0.015, y + 0.003 * d, 0.0270)], 0.0011, dark, to: shin[i]) { _ in V3(0, 0, 1) } }
            }
            bootShaft(s, x, shin[i], 1)
            if !man { crease([V3(x + s * 0.0405, 0.400, 0.010), V3(x + s * 0.0445, 0.340, 0.004), V3(x + s * 0.0435, long ? 0.250 : 0.275, 0)], 0.0011, dark, to: thigh[i]) { _ in V3(s, 0, 0) } }   // it would stand off a man's leaner legs
        }
    }

    // MARK: Accessories

    func buildAccessories() {
        let color = tint.extra, dark = color * 0.62
        if style.apron && style.top.longTop {
            let low = max(style.top.coat ? 240 : 404, 240) as Float
            patch([(-38, 668), (-42, 600), (-58, 548), (-88, 520), (-94, low)], [(38, 668), (42, 600), (58, 548), (88, 520), (94, low)], 0.0110, color, columns: 28)
            patch([(-34, 500), (-34, 446)], [(34, 500), (34, 446)], 0.0135, color * 0.94, border: 0.9)
            for s in [Float(-1), 1] {
                patch(flip(s, [(28, 664), (44, 716)]), flip(s, [(37, 664), (54, 714)]), 0.0110, color * 0.94, border: 0.8, columns: 4)
                patch(flip(s, [(54, 716), (10, 560)]), flip(s, [(44, 718), (0, 560)]), 0.0070, color * 0.94, front: false, border: 0.8, columns: 4)
                patch(flip(s, [(2, 552), (26, 566), (44, 560)]), flip(s, [(2, 540), (26, 530), (44, 534)]), 0.0090, color, front: false, border: 0.9)
            }
            for front in [true, false] { patch([(-140, 552), (0, 549), (140, 552)], [(-140, 540), (0, 537), (140, 540)], front ? 0.0125 : 0.0066, color * 0.92, front: front, border: 0.8, columns: 4) }
        }
        if style.scarf {
            thick = true
            for (y, w, r) in [(Float(0.722), Float(0.066), Float(0.0145)), (0.739, 0.057, 0.0130)] {
                attach(shaded(strand((0...20).map { let a = Float($0) / 20 * 2 * .pi; return V3(sin(a) * w, y - 0.010 * cos(a), cos(a) * (w - 0.004) - 0.004) }, [(r, 0.0115), (r, 0.0115)], color: color, steps: 64, segments: 18) { V3($0.x, 0, $0.z) }) { 0.96 + 0.10 * sin(atan2($0.x, $0.z) * 9 + $0.y * 160) }, to: chest, plain, line)
            }
            thick = false; loose = hang(690, 540)
            patch([(8, 716), (8, 640), (4, 566)], [(40, 716), (42, 640), (40, 566)], 0.0190, color)
            for x in stride(from: Float(6), through: 38, by: 6.4) { ink([(x, 566), (x, 552)], 0.0018, color * 0.9, lift: 0.0200) }
            for y in [Float(600), 588] { ink([(6, y), (39, y)], 0.0013, dark, lift: 0.0215) }
            loose = nil
        }
        if style.glasses {
            if style.shades { lenses() }
            let frame = rgb(46, 40, 44)
            func seat(_ x: Float, _ y: Float) -> V3 { V3(x, y, 0.1000 - (abs(x) - 0.018) * 0.52) }
            for s in [Float(-1), 1] {
                attach(strand((0...20).map { let a = Float($0) / 20 * 2 * .pi; return seat(s * 0.0430 + sin(a) * 0.0250, 0.8500 + cos(a) * 0.0215) }, [(0.0013, 0.0013), (0.0013, 0.0013)], color: frame, steps: 48, segments: 8) { _ in V3(0, 0, 1) }, to: head, plain, nil)
                attach(strand([seat(s * 0.068, 0.852), V3(s * 0.0835, 0.853, 0.045), V3(s * 0.086, 0.850, -0.020)], [(0.0013, 0.0013), (0.0013, 0.0013)], color: frame, steps: 14, segments: 8) { _ in V3(0, 1, 0) }, to: head, plain, nil)
            }
            attach(strand([seat(-0.018, 0.852), V3(0, 0.8555, 0.1035), seat(0.018, 0.852)], [(0.0013, 0.0013), (0.0013, 0.0013)], color: frame, steps: 12, segments: 8) { _ in V3(0, 1, 0) }, to: head, plain, nil)
        }
        buildHeadwear(color, dark)
    }
    /// Over her hair from ear to ear, or behind her neck when a hat is in the way.
    func buildPhones() {
        let c = Body.skull, over = [.none, .clip, .bow, .headband].contains(style.headwear), shell = rgb(236, 230, 220), band = rgb(70, 66, 78), pad = rgb(58, 54, 64), y: Float = 0.868, x: Float = 0.119
        func add(_ m: Mesh) {
            for mat in [Body.toon(""), Body.outline("", width: 0.0022)] { let g = m.geometry(origin: V3(0, 0.755, 0) * slim, outline: mat.cullMode == .front); g.materials = [mat]; phones.addChildNode(SCNNode(geometry: g)) }
        }
        let path: [V3] = (0...18).map { let a = mix(-.pi / 2, .pi / 2, Float($0) / 18); return over ? V3(sin(a) * x, y + cos(a) * (c.y + skullHeight + 0.012 - y), c.z) : V3(sin(a) * x, y - cos(a) * 0.075, c.z - cos(a) * (skullBack + 0.030)) }
        add(strand(path, [(0.0110, 0.0046), (0.0140, 0.0056), (0.0110, 0.0046)], color: band, steps: 60, segments: 16) { over ? $0 - V3(0, y, c.z) : $0 - V3(0, $0.y, c.z) })
        for s in [Float(-1), 1] {
            func disc(_ rows: [(Float, Float, V3)]) -> Mesh { skinRings(rows.map { d, r, color in Ring(c: V3(s * (x + d), y, c.z), side: V3(0, 0, 1), out: V3(0, 1, 0), w: r * 0.92, front: r, back: r, color: color) }, segments: 36) }
            add(disc([(-0.020, 0.026, pad), (-0.018, 0.033, pad), (-0.006, 0.035, pad), (-0.004, 0.032, pad)]))
            add(disc([(-0.005, 0.030, shell), (-0.003, 0.034, shell), (0.008, 0.033, shell), (0.014, 0.027, shell), (0.016, 0.019, tint.extra), (0.018, 0.017, tint.extra), (0.019, 0.010, tint.extra)]))
        }
        phones.isHidden = true; head.addChildNode(phones)
    }
    private func buildHeadwear(_ color: V3, _ dark: V3) {
        let c = Body.skull
        /// Shaped like her hair from a height up, standing `off` it.
        func dome(_ from: Float, _ off: Float, _ color: V3, taller: Float = 0, rows: Int = 26) -> Mesh {
            let h = skullHeight + off + taller, a0 = asin((from - c.y) / h)
            var rings: [Ring] = [Ring(c: V3(0, from + 0.002, c.z), side: V3(1, 0, 0), out: V3(0, 0, 1), w: 0.085, front: 0.085, back: 0.085, color: color * 0.5)]
            for i in 0...rows { let a = mix(a0, .pi / 2, Float(i) / Float(rows)), s = max(0.004, cos(a)); rings.append(Ring(c: V3(0, c.y + h * sin(a), c.z), side: V3(1, 0, 0), out: V3(0, 0, 1), w: (0.109 + off) * s, front: (skullFront + off) * s, back: (skullBack + off) * s, color: color)) }
            return skinRings(rings, segments: 96)
        }
        func ring(_ y: Float, _ off: Float, _ size: (Float, Float), _ color: V3, tip: Float = 0) -> Mesh {
            let s = sqrt(max(0.1, 1 - powf((y - c.y) / (skullHeight + off), 2)))
            return strand((0...28).map { let a = Float($0) / 28 * 2 * .pi; return V3(sin(a) * (0.109 + off) * s, y + tip * cos(a), c.z + cos(a) * ((cos(a) > 0 ? skullFront : skullBack) + off) * s) }, [size, size], color: color, steps: 90, segments: 14) { V3($0.x, 0, $0.z - c.z) }
        }
        switch style.headwear {
        case .none: break
        case .beanie:
            attach(shaded(dome(0.925, 0.021, color, taller: 0.012)) { 0.92 + 0.13 * abs(sin(atan2($0.x, $0.z) * 16)) }, to: head, plain, line)
            attach(shaded(ring(0.928, 0.023, (0.0190, 0.0075), color * 0.92)) { 0.90 + 0.15 * abs(sin(atan2($0.x, $0.z) * 24)) }, to: head, plain, line)
            attach(shaded(ball(V3(0, 1.040, c.z), V3(0.030, 0.028, 0.030), color: simd_min(color * 1.18, V3(repeating: 0.94)))) { 0.92 + 0.12 * sin($0.x * 420) * sin($0.y * 400) }, to: head, plain, line)
        case .cap:
            attach(dome(0.930, 0.024, color), to: head, plain, line)
            let peak = ball(.zero, V3(0.090, 0.0058, 0.088), color: color * 0.86), tip = simd_quatf(angle: 0.20, axis: V3(1, 0, 0))
            var m = peak; m.points = m.points.map { let p = tip.act($0); return p + V3(0, 0.930 - 0.18 * abs(p.x) * abs(p.x) / 0.083, 0.139) }
            attach(m, to: head, plain, line)
            attach(ball(V3(0, c.y + skullHeight + 0.0245, c.z), V3(0.008, 0.005, 0.008), color: dark), to: head, plain, line)
            for k in 0..<6 {
                let a = Float(k) / 6 * 2 * .pi + 0.52
                crease((0...6).map { let e = mix(0.42, 1.50, Float($0) / 6), s = cos(e); return V3(sin(a) * (0.109 + 0.0248) * s, c.y + (skullHeight + 0.0248) * sin(e), c.z + cos(a) * ((cos(a) > 0 ? skullFront : skullBack) + 0.0248) * s) }, 0.0011, dark, to: head) { $0 - c }
            }
        case .beret:
            // The crown under the puff, so no hair shows between it and the band.
            attach(dome(0.960, 0.015, color * 0.88), to: head, plain, line)
            var m = ball(.zero, V3(0.138, 0.038, 0.134), color: color); let lean = simd_quatf(angle: -0.20, axis: V3(0, 0, 1)) * simd_quatf(angle: -0.10, axis: V3(1, 0, 0))
            m.points = m.points.map { lean.act($0) + V3(0.010, 0.988, c.z) }
            attach(m, to: head, plain, line); attach(ring(0.962, 0.014, (0.0070, 0.0050), color * 0.80), to: head, plain, line)
            attach(strand([V3(0.018, 1.022, c.z), V3(0.022, 1.040, c.z)], [(0.0034, 0.0034), (0.0024, 0.0024)], color: dark, steps: 6, segments: 10) { _ in V3(0, 0, 1) }, to: head, plain, line)
        case .witch:
            var m = ball(.zero, V3(0.215, 0.0060, 0.205), color: color); m.points = m.points.map { V3($0.x, $0.y + 0.952 - 0.55 * ($0.x * $0.x) + 0.25 * $0.z * $0.z, $0.z + c.z) }
            attach(m, to: head, plain, line)
            attach(strand([V3(0, 0.948, c.z), V3(0, 1.020, c.z - 0.004), V3(0.006, 1.095, c.z - 0.020), V3(0.030, 1.155, c.z - 0.040), V3(0.072, 1.180, c.z - 0.056)], [(0.114, 0.118), (0.083, 0.085), (0.052, 0.052), (0.026, 0.026), (0.003, 0.003)], color: color, steps: 40, segments: 48) { _ in V3(0, 0, 1) }, to: head, plain, line)
            attach(strand([V3(0, 0.957, c.z), V3(0, 0.968, c.z), V3(0, 0.979, c.z - 0.001)], [(0.1150, 0.1190), (0.1105, 0.1145), (0.1055, 0.1090)], color: rgb(112, 86, 132), steps: 8, segments: 48) { _ in V3(0, 0, 1) }, to: head, plain, line)
        case .headband:
// Over the top from ear to ear.
            attach(strand((0...16).map { let a = mix(-1.42, 1.42, Float($0) / 16); return V3(sin(a) * (0.109 + 0.007), c.y + cos(a) * (skullHeight + 0.006), c.z + 0.030 - 0.020 * abs(sin(a))) }, [(0.0100, 0.0036), (0.0120, 0.0040), (0.0100, 0.0036)], color: color, steps: 60, segments: 14) { V3($0.x, $0.y - c.y, 0) }, to: head, plain, line)
        case .clip:
            // Two slides above her left temple, and a small ribbon behind them.
            func spot(_ turn: Float, _ y: Float, _ off: Float = 0) -> V3 { let r = sqrt(max(0.1, 1 - powf((y - c.y) / (skullHeight + 0.012), 2))) * (1 - 0.06 * smooth(0.93, 0.89, y)); return V3(sin(turn) * (0.114 + off) * r, y, c.z + cos(turn) * (skullFront + 0.014 + off) * r) }
            for (k, y) in [Float(0.932), 0.914].enumerated() {
                attach(strand((0...6).map { let f = Float($0) / 6; return spot(0.52 + f * 0.44, y - f * 0.012 + Float(k) * 0.001) }, [(0.0034, 0.0024), (0.0036, 0.0026), (0.0034, 0.0024)], color: rgb(66, 62, 68), steps: 20, segments: 12) { $0 - c }, to: head, plain, line)
            }
            let at = spot(1.06, 0.893, 0.004), away = normalize(V3(at.x, 0, at.z - c.z)), side = normalize(cross(V3(0, 1, 0), away))
            for s in [Float(-1), 1] {
                attach(strand([at, at + side * s * 0.018 + V3(0, 0.010, 0) + away * 0.004, at + side * s * 0.038 + V3(0, 0.012, 0)], [(0.004, 0.004), (0.013, 0.008), (0.017, 0.004)], color: color, steps: 18, segments: 18) { _ in away }, to: head, plain, line)
                attach(strand([at, at + side * s * 0.008 + V3(0, -0.024, 0) + away * 0.004, at + side * s * 0.016 + V3(0, -0.050, 0) + away * 0.004], [(0.004, 0.003), (0.0065, 0.0028), (0.0085, 0.0024)], color: color * 0.88, steps: 14, segments: 12) { _ in away }, to: head, plain, line)
            }
            attach(ball(at + away * 0.004, V3(0.0075, 0.0085, 0.0075), color: color * 0.9), to: head, plain, line)
        case .bow:
            let at = V3(0.066, 0.984, c.z + 0.050)
            for s in [Float(-1), 1] {
                attach(strand([at, at + V3(s * 0.036, 0.018 - s * 0.012, 0.004), at + V3(s * 0.078, 0.020 - s * 0.030, -0.008)], [(0.008, 0.008), (0.028, 0.016), (0.037, 0.006)], color: color, steps: 18, segments: 18) { _ in V3(0, 0, 1) }, to: head, plain, line)
            }
            attach(ball(at + V3(0, 0, 0.004), V3(0.0140, 0.0160, 0.0140), color: color * 0.86), to: head, plain, line)
        }
    }
}
