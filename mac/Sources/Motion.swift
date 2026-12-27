import Foundation
import simd

/// A dance made for MMD models, turned into poses for our own skeleton. Files are read where they are and never copied:
/// their authors allow personal use but not passing them on.
struct Dance {
    let title: String, file: String, credit: String
    var rounds = 1   // short loops are danced several times
    var begin: Float = 0   // seconds of standing still to skip at the start
    var long = false       // a whole song: only when asked for
    var face: String? = nil   // the author's separate file of expressions, inside `faces`
    /// Dances that have been watched on our characters and whose terms allow this. Add one only after checking both.
    static let known = [
        Dance(title: "UNDEAD", file: "taro2_undead-shorts_59c0b8b86ee6.vmd", credit: "motion by Taro²"),
        Dance(title: "UNDEAD, Short", file: "taro2_undead-shorts_46d9a04fe1d6.vmd", credit: "motion by Taro²"),
        Dance(title: "Pocky Dance", file: "tktk_pocky-dance_4fb010ef6907.vmd", credit: "motion by tktk", face: "tktk/pocky-dance/ポッキーダンスモーション/ポッキーダンス_表情目線.vmd"),
        Dance(title: "Ready Steady", file: "tktk_ready-steady_f01efe3a7a03.vmd", credit: "motion by tktk", long: true, face: "tktk/ready-steady/Ready Steadyモーション/Ready Steady_表情目線.vmd"),
        Dance(title: "Moonwalker", file: "tktk_moonwalker_9ec859fc8413.vmd", credit: "motion by tktk", begin: 6.6, long: true, face: "tktk/moonwalker/MoonWalkerモーション/MoonWalker_表情目線.vmd"),
        Dance(title: "Dance Deggee", file: "tktk_dance-deggee_99be5c4ed38a.vmd", credit: "motion by tktk", long: true, face: "tktk/dance-deggee/Dance Deggeeモーション/Dance Deggee_表情目線.vmd"),
        Dance(title: "Underdog", file: "tktk_underdog_f9a603c5763f.vmd", credit: "motion by tktk", long: true, face: "tktk/underdog/アンダードッグモーション/アンダードッグモーション_表情目線.vmd"),
        Dance(title: "Robot", file: "otocam_emote-vol3_a85e30f5a25e.vmd", credit: "motion by Otokamu", rounds: 2)]
    func load() -> Routine? { Routine(url, rounds: rounds, begin: begin, face: face.map { Dance.faces.appendingPathComponent($0) }) }
    /// Tsukisoi's motion folder. Another can be set with: defaults write local.desktop-mascot motions PATH
    static var folder: URL {
        URL(fileURLWithPath: NSString(string: UserDefaults.standard.string(forKey: "motions") ?? "~/dev/MotionDiffuse/tsukisoi/assets/motions").expandingTildeInPath)
    }
    /// The downloads those motions came from. Without them she still dances, with a calmer face.
    static var faces: URL { folder.appendingPathComponent("../../../community").standardizedFileURL }
    var url: URL { Dance.folder.appendingPathComponent(file) }
    static var here: [Dance] { known.filter { FileManager.default.isReadableFile(atPath: $0.url.path) } }
}

/// Every joint at one moment. Turns are relative to the parent joint, apart from `place` and `turn`, which move the whole body.
struct Stance {
    var place = V3.zero, turn = simd_quatf(angle: 0, axis: V3(0, 1, 0))
    var hips = Stance.still, waist = Stance.still, chest = Stance.still, neck = Stance.still, head = Stance.still
    var limbs = [simd_quatf](repeating: Stance.still, count: 12)   // upper arm, forearm, hand, thigh, shin, foot; screen left first
    var skirt = V3.zero
    var collar = [simd_quatf](repeating: Stance.still, count: 2)   // each shoulder; the upper arms' turns already include it
    var twist = SIMD4<Float>(repeating: 0)   // how much of each upper arm's and forearm's turn is twist along it
    var wound = SIMD4<Float>(repeating: 0)   // the same for the middle of each sleeve: it may pass half a turn, then unwinds instead of flipping over
    static let collarbone = [V3(-0.046, -0.010, 0), V3(0.046, -0.010, 0)]
    var fingers = Stance.open
    /// Relaxed hands, as modelled. See `Body.setFingers` for the order.
    static let open = (0..<12).map { SIMD4<Float>(0, 0, 0, $0 % 6 < 4 ? 0 : 1) }
    /// Hands at ease: fingers a little curled, more toward the little finger.
    static func easy(_ much: Float) -> [SIMD4<Float>] {
        [Float(1), -1].flatMap { s in [0.16, 0.24, 0.31, 0.38].map { SIMD4<Float>(s * $0, s * $0 * 1.25, s * $0 * 0.7, 0) * much } + [SIMD4(0, 0, 0, 1), SIMD4(0, 0, 0, 1)] }
    }
    static let still = simd_quatf(angle: 0, axis: V3(0, 1, 0))

    func mixed(_ o: Stance, _ t: Float) -> Stance {
        var s = Stance()
        s.place = simd_mix(place, o.place, V3(repeating: t)); s.turn = simd_slerp(turn, o.turn, t)
        s.hips = simd_slerp(hips, o.hips, t); s.waist = simd_slerp(waist, o.waist, t); s.chest = simd_slerp(chest, o.chest, t); s.neck = simd_slerp(neck, o.neck, t); s.head = simd_slerp(head, o.head, t)
        for i in 0..<12 { s.limbs[i] = simd_slerp(limbs[i], o.limbs[i], t) }
        s.skirt = simd_mix(skirt, o.skirt, V3(repeating: t))
        s.fingers = zip(fingers, o.fingers).map { simd_mix($0, $1, SIMD4(repeating: t)) }
        for i in 0..<2 { s.collar[i] = simd_slerp(collar[i], o.collar[i], t) }
        s.twist = twist + Stance.short(o.twist - twist) * t; s.wound = wound + (o.wound - wound) * t
        return s
    }
    /// The shorter way round.
    static func short(_ a: SIMD4<Float>) -> SIMD4<Float> { a - 2 * .pi * (a / (2 * .pi)).rounded(.toNearestOrAwayFromZero) }
    var facing: Float { let f = (turn * hips).act(V3(0, 0, 1)); return atan2(f.x, f.z) }
}

final class Routine {
    private var frames: [Stance] = [], looks: [Mood] = []
    /// Her face at one moment, when the file has one.
    private struct Mood { var lid: Float = 0, mouth: Float = 0, happy: Float = 0, smile: Float = 0 }
    private let rounds: Int
    private var once: Float { Float(frames.count - 1) / 30 }
    var length: Float { once * Float(rounds) }
    var hasFace: Bool { !looks.isEmpty }

    func show(_ time: Float, _ e: inout Expression) {
        guard !looks.isEmpty else { return }
        let f = looks[min(looks.count - 1, Int(time.truncatingRemainder(dividingBy: once) * 30))]
        if f.lid > 0.5 { e.lid = 1 }
        e.happy = f.happy > 0.5
        e.mouth = CGFloat((f.mouth * 5).rounded() / 5) * 0.7   // a few steps, so few pictures are needed
        e.smile = f.smile > 0.3 ? 1 : 0.6
    }

    func at(_ time: Float) -> Stance {
        let round = min(Float(rounds - 1), max(0, (time / once).rounded(.down)))
        let f = max(0, min(Float(frames.count - 1), (time - round * once) * 30)), i = min(Int(f), frames.count - 2)
        return frames[i].mixed(frames[i + 1], f - Float(i))
    }

    init?(_ url: URL, rounds: Int = 1, begin: Float = 0, face: URL? = nil) {
        self.rounds = max(1, rounds)
        guard let data = try? Data(contentsOf: url), let tracks = Routine.read(data) else { return nil }
        let last = tracks.values.compactMap { $0.last?.frame }.max() ?? 0
        guard last > 30, last < 30 * 600 else { return nil }
        let first = min(max(0, Int(begin * 30)), last - 30)
        var before = SIMD4<Float>(repeating: 0), extra = before, aim = before   // `extra` is whole turns, let go over half a second
        for f in first...last {
            var s = Routine.pose(tracks, Float(f))
            before += Stance.short(s.twist - before)
            for i in 0..<4 {
                if abs(before[i] + aim[i]) > 3.9 { aim[i] = -2 * .pi * (before[i] / (2 * .pi)).rounded() }
                extra[i] += max(-0.42, min(0.42, aim[i] - extra[i]))
            }
            s.wound = before + extra; frames.append(s)
        }
        looks = Routine.faces(face.flatMap { try? Data(contentsOf: $0) } ?? data, last)
        if first > 0, !looks.isEmpty { looks.removeFirst(first) }
    }

    // MARK: Reading the file

    struct Key { var frame: Int, move: V3, turn: simd_quatf, ease: [SIMD4<Float>] }   // ease for x, y, z and turn

    /// Motion files are little-endian: a 50-byte header, then 111 bytes for each key.
    private static func read(_ d: Data) -> [String: [Key]]? {
        let b = [UInt8](d)
        guard b.count > 54, String(decoding: b[0..<25], as: UTF8.self) == "Vocaloid Motion Data 0002" else { return nil }
        func whole(_ o: Int) -> UInt32 { UInt32(b[o]) | UInt32(b[o + 1]) << 8 | UInt32(b[o + 2]) << 16 | UInt32(b[o + 3]) << 24 }
        func real(_ o: Int) -> Float { Float(bitPattern: whole(o)) }
        let count = Int(whole(50))
        guard count > 0, 54 + count * 111 <= b.count else { return nil }
        var out: [String: [Key]] = [:]
        for i in 0..<count {
            let o = 54 + i * 111
            guard let name = String(bytes: b[o..<o + 15].prefix { $0 != 0 }, encoding: .shiftJIS) else { continue }
            // Mirrored front to back: MMD models face the other way.
            let move = V3(real(o + 19), real(o + 23), -real(o + 27))
            let q = SIMD4<Float>(-real(o + 31), -real(o + 35), real(o + 39), real(o + 43)), size = simd_length(q)
            guard size.isFinite, size > 0.01, move.x.isFinite, move.y.isFinite, move.z.isFinite else { return nil }
            let e = (0..<4).map { c -> SIMD4<Float> in
                func v(_ k: Int) -> Float { Float(b[o + 47 + k]) / 127 }
                return SIMD4(v(c < 2 ? c : 15 + c), v(4 + c), v(8 + c), v(12 + c))
            }
            out[name, default: []].append(Key(frame: Int(whole(o + 15)), move: move, turn: simd_quatf(vector: q / size), ease: e))
        }
        return out.mapValues { $0.sorted { $0.frame < $1.frame } }
    }
    /// Blinks, smiles and lip movements, kept after the joints as 23 bytes each.
    private static func faces(_ d: Data, _ last: Int) -> [Mood] {
        let b = [UInt8](d)
        guard b.count > 54, String(decoding: b[0..<25], as: UTF8.self) == "Vocaloid Motion Data 0002" else { return [] }
        func whole(_ o: Int) -> UInt32 { UInt32(b[o]) | UInt32(b[o + 1]) << 8 | UInt32(b[o + 2]) << 16 | UInt32(b[o + 3]) << 24 }
        let start = 54 + Int(whole(50)) * 111
        guard start + 4 <= b.count else { return [] }
        let count = Int(whole(start))
        guard count > 4, start + 4 + count * 23 <= b.count else { return [] }
        var tracks: [String: [(Int, Float)]] = [:]
        for i in 0..<count {
            let o = start + 4 + i * 23
            guard let name = String(bytes: b[o..<o + 15].prefix { $0 != 0 }, encoding: .shiftJIS) else { continue }
            let v = Float(bitPattern: whole(o + 19))
            tracks[name, default: []].append((Int(whole(o + 15)), v.isFinite ? max(0, min(1, v)) : 0))
        }
        for k in tracks.keys { tracks[k]!.sort { $0.0 < $1.0 } }
        func at(_ name: String, _ f: Int) -> Float {
            guard let t = tracks[name], let i = t.lastIndex(where: { $0.0 <= f }) else { return 0 }
            guard i + 1 < t.count else { return t[i].1 }
            return t[i].1 + (t[i + 1].1 - t[i].1) * Float(f - t[i].0) / Float(max(1, t[i + 1].0 - t[i].0))
        }
        return (0...last).map { f in
            Mood(lid: at("まばたき", f), mouth: max(at("あ", f), at("お", f) * 0.8, at("え", f) * 0.6, at("う", f) * 0.4, at("い", f) * 0.3), happy: at("笑い", f), smile: max(at("にこり", f), at("にやり", f), at("口角上げ", f)))
        }
    }
    private static func eased(_ c: SIMD4<Float>, _ x: Float) -> Float {
        if abs(c.x - c.y) < 0.001 && abs(c.z - c.w) < 0.001 { return x }
        var lo: Float = 0, hi: Float = 1
        for _ in 0..<14 { let t = (lo + hi) / 2, u = 1 - t; if 3 * u * u * t * c.x + 3 * u * t * t * c.z + t * t * t < x { lo = t } else { hi = t } }
        let t = (lo + hi) / 2, u = 1 - t
        return 3 * u * u * t * c.y + 3 * u * t * t * c.w + t * t * t
    }
    private static func sample(_ keys: [Key]?, _ f: Float) -> (V3, simd_quatf) {
        guard let keys, let first = keys.first, let last = keys.last else { return (.zero, Stance.still) }
        if f <= Float(first.frame) { return (first.move, first.turn) }
        if f >= Float(last.frame) { return (last.move, last.turn) }
        var lo = 0, hi = keys.count - 1
        while hi - lo > 1 { let m = (lo + hi) / 2; if Float(keys[m].frame) <= f { lo = m } else { hi = m } }
        let a = keys[lo], b = keys[hi], x = (f - Float(a.frame)) / Float(max(1, b.frame - a.frame))
        let t = V3(eased(b.ease[0], x), eased(b.ease[1], x), eased(b.ease[2], x))
        return (a.move + (b.move - a.move) * t, simd_slerp(a.turn, b.turn, eased(b.ease[3], x)))
    }

    // MARK: Fitting it to her

    // Her joints, in body heights: hips, the legs below them, and the ankle's resting place.
    private static let hip = V3(0, 0.5, 0), leg = V3(0.0396, -0.125, -0.0032), ankle = V3(0.0396, 0.085, -0.008), upper: Float = 0.14, lower: Float = 0.15
    /// Her legs against an MMD model's, so steps suit her size.
    private static let scale: Float = 0.29 / 10.38

    /// Unchanged up to `free`, then easing toward `most`.
    private static func soft(_ x: Float, _ free: Float, _ most: Float) -> Float { x <= free ? x : free + (most - free) * tanh((x - free) / (most - free)) }
    /// Everyday leaning passes through as danced; only deep bends are held back, to stay modest and keep the skirt hanging properly.
    private static func upright(_ q: simd_quatf, _ free: Float, _ most: Float) -> simd_quatf {
        let up = q.act(V3(0, 1, 0)), lean = acos(max(-1, min(1, up.y))), axis = simd_cross(up, V3(0, 1, 0))
        guard lean > 0.001, simd_length(axis) > 0.0001 else { return q }
        return simd_quatf(angle: lean - soft(lean, free, most), axis: simd_normalize(axis)) * q
    }

    private static func pose(_ all: [String: [Key]], _ f: Float) -> Stance {
        func turn(_ n: String) -> simd_quatf { sample(all[n], f).1 }
        func move(_ n: String) -> V3 { sample(all[n], f).0 }
        var s = Stance()
        s.turn = turn("センター") * turn("グルーブ")
        s.place = hip - s.turn.act(hip) + (move("センター") + move("グルーブ")) * scale
        if s.place.y < 0 { s.place.y = -soft(-s.place.y, 0.040, 0.070) }   // a dip, not a squat
        s.hips = upright(turn("下半身"), 0.20, 0.32)
        let chest = upright(turn("上半身") * turn("上半身2"), 0.38, 0.58)
        let low = upright(turn("上半身"), 0.38, 0.58)
        s.waist = s.hips.inverse * low; s.chest = low.inverse * chest
        s.neck = turn("首"); s.head = turn("頭")
        let pelvis = s.turn * s.hips
        for i in 0..<2 {
            let side = i == 0 ? "右" : "左", x: Float = i == 0 ? -1 : 1
            // MMD arms rest held out at a slant; hers hang down. Line the two up first.
            func slant(_ a: Float) -> simd_quatf { simd_quatf(angle: x * a, axis: V3(0, 0, 1)) }
            let shoulder = turn(side + "肩P"), arm = shoulder * turn(side + "肩") * shoulder.inverse * turn(side + "腕") * turn(side + "腕捩")
            let fore = arm * turn(side + "ひじ") * turn(side + "手捩"), hand = fore * turn(side + "手首")
            s.collar[i] = shoulder * turn(side + "肩")
            func roll(_ a: Float, _ n: String) -> Float { let q = slant(-a) * turn(side + n) * slant(a); return 2 * atan2(q.imag.y, q.real) }
            s.twist[i] = roll(0.742, "腕捩"); s.twist[2 + i] = roll(0.852, "手捩")
            let a = arm * slant(0.742), b = fore * slant(0.852), c = hand * slant(0.90)
            s.limbs[i] = a; s.limbs[2 + i] = a.inverse * b; s.limbs[4 + i] = b.inverse * c
            // Fingers curl about one axis, so three angles and a little sideways spread say it all. Thumbs turn more freely.
            let hang = slant(0.90)
            func local(_ n: String) -> simd_quatf { hang.inverse * turn(side + n) * hang }
            func about(_ v: Float, _ w: Float) -> Float { 2 * atan2(w < 0 ? -v : v, abs(w)) }
            for (k, name) in ["人指", "中指", "薬指", "小指"].enumerated() {
                let q = ["１", "２", "３"].map { local(name + $0) }
                // Toward the palm is positive while limiting, then back to her own axes.
                func curl(_ j: Int, _ most: Float) -> Float { -x * max(-0.35, min(most, -x * about(q[j].imag.z, q[j].real))) }
                s.fingers[i * 6 + k] = SIMD4(curl(0, 1.5), curl(1, 1.8), curl(2, 1.2), max(-0.35, min(0.35, about(q[0].imag.x, q[0].real))))
            }
            for (k, q) in [local("親指０") * local("親指１"), local("親指２")].enumerated() { s.fingers[i * 6 + 4 + k] = q.real < 0 ? -q.vector : q.vector }
            // Feet go where the dance puts them, and the knees follow.
            let top = s.place + s.turn.act(hip + s.hips.act(leg * V3(x, 1, 1)))
            let foot = turn(side + "足ＩＫ")
            var reach = ankle * V3(x, 1, 1) + move(side + "足ＩＫ") * scale - top
            let far = min(max(simd_length(reach), 0.06), (upper + lower) * 0.9995), along = simd_normalize(reach)
            reach = along * far
            let ahead = (pelvis * turn(side + "足")).act(V3(0, 0, 1))
            let front = simd_normalize(ahead - along * simd_dot(ahead, along))
            let bend = acos(max(-1, min(1, (upper * upper + far * far - lower * lower) / (2 * upper * far))))
            let knee = along * (upper * cos(bend)) + front * (upper * sin(bend))
            func aim(_ way: V3) -> simd_quatf {
                let y = -simd_normalize(way), across = simd_normalize(simd_cross(y, front)), z = simd_cross(across, y)
                return simd_quatf(simd_float3x3(across, y, z))
            }
            let thigh = aim(knee), shin = aim(reach - knee)
            let flat = V3(0, -1.066, 1.91), toe = move(side + "つま先ＩＫ")
            let sole = foot * simd_quatf(from: simd_normalize(flat), to: simd_normalize(flat + toe))
            s.limbs[6 + i] = pelvis.inverse * thigh; s.limbs[8 + i] = thigh.inverse * shin; s.limbs[10 + i] = shin.inverse * sole
            let hangs = s.limbs[6 + i].act(V3(0, -1, 0))
            s.skirt[i] = hangs.z * (hangs.z > 0 ? 0.17 : 0.13);   // high steps lift the skirt with them
            s.skirt.z += hangs.x * 0.02
        }
        return s
    }
}
