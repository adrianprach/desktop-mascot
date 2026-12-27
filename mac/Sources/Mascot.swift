import AppKit
import SceneKit
import simd

/// Joint angles in radians, eased toward a target every frame.
struct Pose {
    var yaw: Float = 0, lean: Float = 0, roll: Float = 0, twist: Float = 0
    var headYaw: Float = 0, headPitch: Float = 0, headRoll: Float = 0
    // Index 0 is the limb on screen left when she faces you.
    var armSwing = SIMD2<Float>(0, 0), armOut = SIMD2<Float>(0, 0), elbow = SIMD2<Float>(0.12, 0.12), elbowOut = SIMD2<Float>(0, 0)
    var thigh = SIMD2<Float>(0, 0), knee = SIMD2<Float>(0, 0)
    var lift = SIMD2<Float>(0, 0)   // hands bent back at the wrist, to lie flat
    var palm = SIMD2<Float>(0, 0)   // forearms rolled so the palms face down
    var wrist = SIMD2<Float>(0, 0), curl = SIMD2<Float>(1, 1)   // hands turned outward, and how closed they are
    var point = SIMD2<Float>(0, 0)   // index finger held straight while the others curl
    var tilt: Float = 0      // hips toward the leg she rests on

    mutating func ease(to t: Pose, _ k: Float) {
        yaw += (t.yaw - yaw) * min(1, k * 0.6); lean += (t.lean - lean) * k; roll += (t.roll - roll) * k; twist += (t.twist - twist) * k; tilt += (t.tilt - tilt) * k * 0.4
        headYaw += (t.headYaw - headYaw) * k * 0.7; headPitch += (t.headPitch - headPitch) * k * 0.7; headRoll += (t.headRoll - headRoll) * k * 0.7
        armSwing += (t.armSwing - armSwing) * k; armOut += (t.armOut - armOut) * k; elbow += (t.elbow - elbow) * k; elbowOut += (t.elbowOut - elbowOut) * k
        palm += (t.palm - palm) * k; lift += (t.lift - lift) * k; wrist += (t.wrist - wrist) * k; curl += (t.curl - curl) * k; point += (t.point - point) * k
        thigh += (t.thigh - thigh) * min(1, k * 1.6); knee += (t.knee - knee) * min(1, k * 1.6)
    }
}

enum Mode: String { case idle, walk, held, fall, wave, stretch, spin, sulk, sleep, sit, chair, yawn, dance, routine, bow, think, hips, behind, own, habit }

/// What she is doing and where. Positions are screen points; other lengths and speeds are in body heights.
final class Mascot {
    let stage: Stage
    private var lines: Look.Lines { stage.style.nature.lines }
    var height: CGFloat = 280
    var chatty = true
    /// Stays where she is while she is being customised.
    var posing = false { didSet { if posing && ![.held, .fall].contains(mode) { enter(.idle) }; quiet = 0 } }
    private(set) var mode = Mode.idle
    private(set) var feet = CGPoint.zero
    private(set) var pats = 0
    private(set) var pose = Pose()
    private(set) var face = Expression()
    private(set) var area = CGRect.zero
    var onSay: (String) -> Void = { _ in }
    var onPat: () -> Void = {}
    /// A dance from the library, when there is one. Otherwise she does her own little one.
    /// Only short ones when she starts by herself.
    var borrow: (_ short: Bool) -> Routine? = { _ in nil }

    /// Time she is keeping, and the clock she goes by.
    var focusLength = Countdown.focus, restLength = Countdown.rest
    var countdown: Countdown?, now: () -> Date = { Date() }, shown = false
    var onRing: () -> Void = {}
    /// How she knows the time of day and the like, asked every few seconds. Nil when she is not to notice.
    var senses: (() -> Senses)?
    var memory = Memory(), late = false
    private var senseIn: Float = 7, peek: Float = 0   // and how far she has lowered her newspaper to look at you

    private var clock: Float = 0, time: Float = 0, quiet: Float = 0, stride: Float = 0
    private var nextMove: Float = 4, nextLine: Float = 90, blink: Float = 2, talk: Float = 0
    private var happy: Float = 0, surprise: Float = 0, crouch: Float = 0, spin: Float = 0
    private(set) var seated = false
    private var seat: Float = 0, restFor: Float = 0, yawnIn: Float = 0, side: Float = 1   // seat runs from standing (0) to kneeling (1)
    private(set) var onChair = false     // rather than kneeling on the floor
    private(set) var habit = Habit.sigh
    private var next: Habit?, habitIn: Float = 10   // one she will start once she is on the chair, and when she next fidgets there
    private var perch: Float = 0, chairIn: Float = 0   // 1 while folded for the chair instead of the floor, and how far the chair has appeared
    private var routine: Routine?, step: Float = 0, joining: Float = 0   // a borrowed dance, where it has got to, and how far she has joined in
    private var fall: Float = 0, goal: CGFloat = 0, pokes = 0
    private var swing: Float = 0, swingSpeed: Float = 0
    private var trail = Swing()
    private var lastFeet = CGPoint.zero
    private var pointer = CGPoint.zero, rubbed: CGFloat = 0
    private var pressed: CGPoint?

    init(stage: Stage) { self.stage = stage }

    func place(_ p: CGPoint, falling: Bool) {
        feet = p; lastFeet = p; fall = 0
        enter(falling ? .fall : .idle)
    }
    private func enter(_ m: Mode) {
        next = nil
        // Neither a yawn nor nodding off makes her get up.
        if (m == .sit || m == .chair) && (!seated || onChair != (m == .chair)) { onChair = m == .chair; restFor = .random(in: 14...30); yawnIn = .random(in: 6...20); habitIn = .random(in: 5...12); side = pointer.x < feet.x ? -1 : 1 }
        if m != .yawn && !(m == .sleep && seated) && !(m == .habit && habit.seated) { seated = m == .sit || m == .chair }
        mode = m; time = 0; spin = 0
    }
    private var nature: Look { stage.style.nature }
    private var tall: CGFloat { CGFloat(stage.style.height.scale) }
    /// How far her head has come down, in body heights.
    var sunk: CGFloat { CGFloat(mix(0.30, 0.227, perch) * smooth(0, 1, seat)) * tall }
    /// The middle of her head when she stands.
    var brow: CGFloat { stage.body.brow }
    private var sitting: Mode { !seated ? .idle : onChair ? .chair : .sit }
    func say(_ lines: [String], always: Bool = false) {
        guard chatty || always else { return }
        let line = lines.randomElement()!
        talk = min(1.6, 0.4 + Float(line.count) * 0.04)
        onSay(line)
    }

    // MARK: Touch

    func overHead(_ p: CGPoint) -> Bool { hypot(p.x - feet.x, p.y - feet.y - (brow - sunk) * height) < 0.125 * height }
    func over(_ p: CGPoint) -> Bool {
        let x = abs(p.x - feet.x) / height / tall, y = (p.y - feet.y) / height
        let hem = 0.33 * tall - sunk
        return overHead(p) || (y > 0 && y <= hem && x < 0.105) || (y > hem && y < 0.76 * tall - sunk && x < 0.165)
    }
    func press(_ p: CGPoint) { if over(p) { pressed = p } }
    func drag(_ p: CGPoint) {
        guard let from = pressed, mode != .held, hypot(p.x - from.x, p.y - from.y) > 6 else { return }
        enter(.held); quiet = 0; happy = 0
        say(lines.held)
    }
    func release() {
        guard pressed != nil else { return }
        pressed = nil
        if mode == .held { fall = 0; enter(.fall) } else { poke() }
    }
    private func wake() { quiet = 0; enter(.idle); surprise = 0.4; say(lines.woken) }
    private func poke() {
        quiet = 0
        if mode == .sleep { wake(); return }
        if mode == .sulk || mode == .fall { return }
        pokes += 1
        if pokes >= 4 { pokes = 0; enter(.sulk); say(lines.sulk); return }
        surprise = 0.7; fall = 1.5; enter(.fall)
        say(lines.poke)
    }
    private func pat() {
        quiet = 0
        if mode == .sleep { wake(); return }
        if mode == .sulk && time < 2 { return }
        if ![.idle, .fall, .sit, .chair].contains(mode) { enter(sitting) }
        happy = 2; pats += 1
        onPat()
        if talk <= 0 { say(lines.pat) }
    }

    // MARK: Each frame

    /// Become another character: a small hop, and they say hello.
    func become(_ look: Look) { become(look.style) }
    func become(_ style: Style) {
        guard style != stage.style else { return }
        wear(style)
        guard mode != .held && mode != .fall else { return }
        quiet = 0; surprise = 0.3; fall = 1.3; enter(.fall)
        say(lines.hello)
    }
    /// Change one thing about her on the spot, while she is being customised.
    func wear(_ style: Style) { stage.wear(style); stage.body.show(face); quiet = 0 }
    func perform(_ m: Mode) { enter(m) }
    /// Start a habit. Those on the chair wait until she sits.
    func perform(_ h: Habit) {
        guard mode != .held && mode != .fall else { return }
        if h.seated && !(seated && onChair && seat >= 1) { enter(.chair); restFor = 30; yawnIn = 30; next = h } else { habit = h; enter(.habit) }
    }
    func ask(_ h: Habit) {
        quiet = 0; perform(h)
        if h == .clock && countdown == nil { say(["It's \(now().formatted(date: .omitted, time: .shortened))."], always: true) }
    }
    /// A request from the menu. She finishes falling or being carried first.
    func ask(_ m: Mode) {
        guard mode != .held && mode != .fall else { return }
        quiet = 0
        if m == .dance, let r = borrow(false) { perform(r); return }
        enter(seated && m == sitting ? .idle : m)
    }
    /// Dance along to a motion file, once it has been read.
    func perform(_ r: Routine) {
        guard mode != .held && mode != .fall else { return }
        quiet = 0; routine = r; step = 0; joining = 0
        enter(.routine)
    }
    func walk(to x: CGFloat) { goal = x; enter(.walk) }

    private func chooseNext() {
        nextMove = 4 + Float.random(in: 0...7)
        if late && Int.random(in: 0..<5) == 0 { enter(.yawn); return }
        if countdown?.kind == .timer && Int.random(in: 0..<3) == 0 { perform(Habit.clock); return }
        if quiet > 300 { enter(.chair); yawnIn = 3; return }   // and then she nods off
        switch Int.random(in: 0..<30) {
        case 0: enter(.wave)
        case 1: enter(.stretch)
        case 2: enter(.spin)
        case 3, 4: enter(.sit); if talk <= 0 && Int.random(in: 0..<3) == 0 { say(lines.sit) }
        case 5: enter(.yawn)
        case 14: enter(.think)
        case 15: enter(.hips)
        case 16: enter(.behind)
        case 19: enter(.own)
        case 17, 18: enter(.chair); if talk <= 0 && Int.random(in: 0..<3) == 0 { say(lines.chair) }
        case 20...27: perform(Habit.allCases.filter { !$0.seated || Int.random(in: 0..<3) == 0 }.randomElement()!)
        case 6: if let r = borrow(true) { let q = quiet; perform(r); quiet = q } else { enter(.dance) }
        default:
            let edge = 0.25 * height
            let low = max(area.minX + edge, feet.x - 3 * height), high = min(area.maxX - edge, feet.x + 3 * height)
            if high > low { walk(to: .random(in: low...high)) }
        }
    }

    func tick(_ step: Float, pointer p: CGPoint, area a: CGRect) {
        let dt = min(step, 0.1)
        area = a
        clock += dt; time += dt; quiet += dt
        if pressed == nil && overHead(p) && overHead(pointer) {
            rubbed += hypot(p.x - pointer.x, p.y - pointer.y)
            if rubbed > height * 0.8 { rubbed = 0; pat() }
        }
        rubbed = max(0, rubbed - CGFloat(dt) * height * 0.25)
        pointer = p
        if focusing { quiet = min(quiet, 60) }   // working is not being left alone
        senseIn -= dt
        if senseIn <= 0 { senseIn = 5; if let s = senses?() { notice(s) } }
        move(dt); watch()
        animate(dt)
    }

    private func move(_ dt: Float) {
        let h = height
        let air = mode == .held || mode == .fall
        if !air {
            // The floor moves when the Dock or display changes.
            if feet.y > area.minY + 1 { fall = 0; enter(.fall) } else { feet.y = area.minY }
            feet.x = min(max(feet.x, area.minX + 0.2 * h), area.maxX - 0.2 * h)
        }
        switch mode {
        case .idle:
            if focusing && time > 1.5 && happy <= 0 && !posing { perform(Habit.study); return }
            if time > nextMove && happy <= 0 && !posing { chooseNext() }
            nextLine -= dt
            if nextLine <= 0 && !focusing { say(lines.idle); nextLine = .random(in: 120...260) }
            if time > 6 { pokes = 0 }
        case .walk:
            let gap = goal - feet.x, step = CGFloat(gait.speed * dt) * h
            if abs(gap) <= step { feet.x = goal; enter(.idle) } else { feet.x += gap > 0 ? step : -step }
        case .held:
            let k = CGFloat(1 - exp(-18 * dt))
            feet.x += (pointer.x - feet.x) * k
            feet.y += (pointer.y - (brow + 0.01) * h - feet.y) * k
        case .fall:
            fall -= 7 * dt
            feet.y += CGFloat(fall * dt) * h
            feet.x = min(max(feet.x, area.minX + 0.2 * h), area.maxX - 0.2 * h)
            if feet.y <= area.minY {
                feet.y = area.minY
                crouch = min(1, abs(fall) * 0.28)
                if fall < -2.2 && talk <= 0 { say(lines.landed) }
                enter(.idle)
            }
        case .wave: if time > 2.4 { enter(.idle) }
        case .stretch: if time > 3 { enter(.idle) }
        case .spin:
            spin = 2 * .pi * smooth(0, 1.1, time)
            if time > 1.3 { enter(.idle) }
        case .sulk: if time > 6 { enter(.idle) }
        case .bow: if time > 2.6 { enter(.idle) }
        case .own: if time > 5 { enter(.idle) }
        case .habit: if time > habit.length && !(habit == .clock && lastMoments) { if focusing && habit.desk { perform(studying) } else { enter(sitting) } }
        case .think, .hips, .behind: if time > 7 { enter(.idle) }
        case .sit, .chair:
            if let h = next { if seat >= 1 { perform(h) }; return }
            if focusing && time > 2 && happy <= 0 { perform(Habit.study); return }
            restFor -= dt; yawnIn -= dt; if onChair { habitIn -= dt }
            if habitIn <= 0 && onChair && seat >= 1 && happy <= 0 && quiet < 300 && restFor > 1 { habitIn = .random(in: 8...16); perform(Habit.allCases.filter(\.seated).randomElement()!); return }
            if happy > 0 { restFor = max(restFor, 3) }
            if yawnIn <= 0 && happy <= 0 { yawnIn = 60; enter(.yawn) } else if restFor <= 0 { enter(.idle) }
        case .yawn:
            if time > 3.4 {
                if quiet > 300 { if onChair && seated { enter(.sleep) } else { enter(.chair); yawnIn = 3 }; return }   // she only nods off on the chair
                if Int.random(in: 0..<3) == 0 { say(lines.yawned) }
                enter(sitting)
            }
        case .dance:
            spin = 2 * .pi * smooth(0, 1, (time * Mascot.beat - 16) / 2)
            if time * Mascot.beat > 20.5 { say(lines.danced); enter(.idle) }
        case .routine:
            step += dt
            if step >= (routine?.length ?? 0) - 0.4 { say(lines.danced); enter(.idle) }
        case .sleep: break
        }
    }

    /// How she walks: pace in body heights a second, steps a second (in radians) and how far each leg swings. The three go together, or her feet slide.
    private var gait: (speed: Float, steps: Float, reach: Float) {
        switch nature {
        case .original: (0.34, 5.0, 0.42)
        case .blazer: (0.31, 4.3, 0.445)
        case .buns: (0.27, 5.2, 0.32)
        case .bob: (0.45, 5.9, 0.47)
        case .ponytail: (0.38, 5.7, 0.41)
        case .pip: (0.40, 5.8, 0.42)
        case .mira: (0.32, 4.8, 0.40)
        }
    }
    /// Hands resting on her hips where a pocket would be: swing, out, elbow, elbow out.
    private static let pocket = SIMD4<Float>(-0.179, 0.270, 0.477, -0.695)
    /// Hands on her hips, elbows wide.
    private static let akimbo = SIMD4<Float>(-0.332, 0.642, 0.422, -1.495)
    /// Hands held behind her back.
    private static let clasped = SIMD4<Float>(-0.433, -0.020, -0.090, -0.796)
    private static func set(_ t: inout Pose, _ i: Int, _ a: SIMD4<Float>) { t.armSwing[i] = a[0]; t.armOut[i] = a[1]; t.elbow[i] = a[2]; t.elbowOut[i] = a[3] }

    /// Arm angles for a hand resting in her lap: swing, out, elbow, elbow out.
    private var lap: SIMD4<Float> { onChair && seated ? (stage.style.top.longTop ? [0.411, 0.064, 0.400, -0.722] : [0.373, 0.015, 0.397, -0.619]) : stage.style.top.longTop ? [0.38, -0.02, 0.20, -0.26] : [0.30, -0.04, 0.22, -0.26] }
    /// Dance beats a second.
    static let beat: Float = 1.9

    private func animate(_ dt: Float) {
        var t = Pose()
        let h = Float(height), near = hypot(pointer.x - feet.x, pointer.y - feet.y - (brow - sunk) * height) < 0.62 * height
        peek = max(0, min(1, peek + (near ? 3 : -1.5) * dt))
        let dx = Float(pointer.x - feet.x) / h, dy = Float(pointer.y - feet.y) / h - Float(brow - sunk)
        let breath = sin(clock * (mode == .sleep ? 1.4 : 2.2))
        var e = Expression()
        var k = 1 - exp(-9 * dt)
        t.armOut = SIMD2(repeating: 0.02 + breath * 0.012)
        t.lean = breath * 0.008
        if !seated && [.idle, .wave, .sleep, .sulk, .yawn, .think, .hips, .behind, .own, .habit].contains(mode) {
            // At ease: weight on one leg and then the other, that knee straight and the other soft, arms loose at her sides.
            let w = tanh(3 * sin(clock * 0.21 + 0.8))
            t.tilt = 0.035 * w
            let soft = SIMD2(max(0, w), max(0, -w))
            t.thigh = -0.13 * soft; t.knee = 0.25 * soft
            t.armSwing = SIMD2(0.02, 0.02) - 0.05 * soft
            t.armOut = SIMD2(repeating: -0.075 + breath * 0.010); t.elbow = SIMD2(repeating: 0.26) + 0.08 * soft
            t.lean -= 0.02
            // Everyone stands her own way.
            switch nature {
            case .original: t.lean += 0.015; t.headPitch += 0.03
            case .blazer: t.lean -= 0.045; t.tilt *= 1.25   // leaning back, all her weight on one leg
            case .buns:
                // Hands together in front of her.
                for i in 0..<2 { Mascot.set(&t, i, [0.21, -0.17 + breath * 0.008, 0.18, -0.16]) }
            case .bob: t.armOut += SIMD2(repeating: 0.03); t.lean += 0.05; t.roll += sin(clock * 2.2) * 0.012   // never quite still
            case .pip: t.tilt *= 1.15; t.lean -= 0.02; t.headRoll += 0.04; t.roll += sin(clock * 1.5) * 0.010   // rocking a little, pleased with herself
            case .mira:   // chin up, one hand on her hip
                Mascot.set(&t, 1, Mascot.akimbo); t.wrist[1] = 0.35; t.curl[1] = 1.8
                t.tilt *= 1.1; t.lean -= 0.03
            case .ponytail: t.tilt *= 0.72; t.thigh *= 0.5; t.knee *= 0.5; t.elbow -= SIMD2(repeating: 0.12); t.lean -= 0.02   // straight as a ruler
            }
        }

        if [.idle, .wave, .sit, .chair, .think, .hips, .behind, .own, .habit].contains(mode) {
            // Eyes first, then head, then shoulders follow the pointer.
            let turn = atan2(dx, 0.9)
            t.headYaw = max(-0.55, min(0.55, turn * 0.6)); t.yaw = max(-0.45, min(0.45, turn * 0.32))
            t.headYaw -= t.yaw * 0.4
            t.headPitch = max(-0.35, min(0.3, -dy * 0.35))
            t.headRoll = sin(clock * 0.7) * 0.03
            if !seated { t.headPitch += nature == .original ? 0.04 : nature == .ponytail ? -0.04 : nature == .mira ? -0.07 : 0; t.headRoll += nature == .buns ? 0.05 : nature == .blazer ? -0.05 : 0 }
            e.gaze = SIMD2(Double((max(-1, min(1, dx * 1.4)) * 4).rounded() / 4), Double((max(-1, min(1, dy * 1.4)) * 4).rounded() / 4))
            t.roll = sin(clock * 0.8) * 0.008
        }
        switch mode {
        case .walk:
            let g = gait; stride += dt * g.steps
            let s = sin(stride), c = cos(stride)
            t.yaw = goal > feet.x ? 1.2 : -1.2
            t.thigh = SIMD2(-s, s) * g.reach
            t.knee = SIMD2(0.12 + 0.75 * max(0, c), 0.12 + 0.75 * max(0, -c))
            t.armSwing = SIMD2(s, -s) * 0.4
            t.elbow = SIMD2(repeating: 0.3)
            t.twist = s * 0.07; t.lean = 0.05
            t.headPitch = 0.06 + abs(c) * 0.03
            switch nature {
            case .original: break
            case .blazer:   // strolling, hands on her hips
                for i in 0..<2 { Mascot.set(&t, i, Mascot.pocket) }
                t.wrist = SIMD2(repeating: 0.3); t.curl = SIMD2(repeating: 1.6); t.lean = -0.03; t.twist = s * 0.10; t.headPitch -= 0.04
            case .buns: t.armSwing *= 0.45; t.elbow = SIMD2(repeating: 0.55); t.headRoll = s * 0.06; t.lean = 0.06   // small soft steps
            case .bob: t.armSwing *= 1.7; t.elbow = SIMD2(repeating: 0.85); t.knee += SIMD2(repeating: 0.10); t.lean = 0.09; t.roll = s * 0.03; e.smile = 0.5   // half running already
            case .pip: t.armSwing *= 1.35; t.elbow = SIMD2(repeating: 0.45); t.headRoll = s * 0.05; t.lean = 0.02; t.headPitch -= 0.05; e.smile = 0.4   // a bit of a skip
            case .mira:   // in no hurry, hands behind her back, nose in the air
                for i in 0..<2 { Mascot.set(&t, i, Mascot.clasped) }
                t.wrist = SIMD2(0.55, 0.75); t.curl = SIMD2(repeating: 1.5); t.lean = -0.02; t.twist = s * 0.05; t.headPitch = -0.07; e.smile = 0.3
            case .ponytail: t.elbow = SIMD2(repeating: 0.14); t.lean = 0; t.twist = s * 0.03; t.headPitch = 0; t.armSwing *= 1.1   // marching
            }
            k = 1 - exp(-16 * dt)
        case .held:
            let s = sin(clock * 7)
            t.thigh = SIMD2(-0.15 + s * 0.3, -0.15 - s * 0.3); t.knee = SIMD2(0.45 - s * 0.25, 0.45 + s * 0.25)
            t.armOut = SIMD2(repeating: 0.55 + sin(clock * 5) * 0.1); t.elbow = SIMD2(repeating: 0.35)
            t.headPitch = 0.12
        case .fall:
            t.armOut = SIMD2(repeating: 1.1); t.elbow = SIMD2(repeating: 0.3)
            t.thigh = SIMD2(-0.35, -0.1); t.knee = SIMD2(0.6, 0.35)
            k = 1 - exp(-14 * dt)
        case .wave:
            t.armOut = SIMD2(1.9, -0.06); t.elbow = SIMD2(0.1, 0.28)
            t.elbowOut = SIMD2(0.75 + sin(clock * 11) * 0.38, 0)
            t.headRoll = 0.1; e.smile = 0.5
        case .stretch:
            let up = smooth(0, 0.7, time) * (1 - smooth(2.2, 2.8, time))
            t.armOut = SIMD2(repeating: 0.05 + 2.75 * up); t.elbowOut = SIMD2(repeating: 0.25 * up)
            t.lean = -0.12 * up; t.headPitch = -0.2 * up; t.roll = sin(time * 3) * 0.05 * up
            e.lid = up > 0.5 ? 1 : 0; e.mouth = up > 0.5 ? 0.6 : 0
        case .spin:
            t.armOut = SIMD2(repeating: 0.5)
        case .sulk:
            t.yaw = .pi * 0.94; t.headPitch = 0.22; t.lean = 0.04
        case .sleep:
            t.headPitch = 0.42 + breath * 0.04; t.headRoll = 0.14; t.lean = 0.06 + breath * 0.012
            t.roll = sin(clock * 0.5) * 0.02
            e.lid = 1
            if seated { restHands(&t); t.yaw = side * 0.5; if onChair { t.lean += 0.04 } }
        case .sit:
            // Hands in her lap.
            restHands(&t)
            // Turned a little to one side, so she reads as kneeling.
            t.lean = 0.07 + breath * 0.008; t.yaw = t.yaw * 0.3 + side * 0.5; t.headYaw -= side * 0.30
        case .chair:
            // Upright, hands in her lap, idly swinging one foot and then the other.
            restHands(&t); t.yaw = side * 0.5; t.headYaw -= side * 0.30; t.lean = 0.02 + breath * 0.008
            let kick = sin(clock * 2.1) * smooth(0.95, 1, seat) * max(0, sin(clock * 0.35))
            t.knee = SIMD2(max(0, kick), max(0, -kick)) * -0.42
            switch nature {
            case .original: t.lean += 0.05; t.headPitch += 0.05
            case .blazer: t.lean -= 0.10; t.headRoll -= 0.06
            case .buns: t.headRoll += 0.06
            case .bob: let quick = sin(clock * 5) * smooth(0.95, 1, seat); t.knee = SIMD2(max(0, quick), max(0, -quick)) * -0.38; t.roll += sin(clock * 2.5) * 0.02
            case .pip: t.headRoll += sin(clock * 1.2) * 0.05; t.lean -= 0.03
            case .mira: t.knee = .zero; t.lean -= 0.06; t.headPitch -= 0.07; t.headRoll += 0.05
            case .ponytail: t.knee = .zero; t.lean -= 0.02; t.headPitch -= 0.04
            }
        case .bow:
            // A polite bow from the waist, hands together in front.
            let down = smooth(0.1, 0.8, time) * (1 - smooth(1.6, 2.4, time))
            t.lean = 0.52 * down; t.headPitch = 0.16 * down + t.lean * 0.5
            t.armSwing = SIMD2(repeating: 0.21 + 0.25 * down); t.armOut = SIMD2(repeating: -0.17); t.elbow = SIMD2(repeating: 0.18); t.elbowOut = SIMD2(repeating: -0.16)
            t.thigh = .zero; t.knee = .zero; e.lid = down > 0.5 ? 1 : 0
            k = 1 - exp(-12 * dt)
        case .think:
            // One hand to her chin, the other holding that elbow, looking up at nothing.
            t.armSwing = SIMD2(1.022, 0.182); t.armOut = SIMD2(-0.650, 0.000); t.elbow = SIMD2(0.240, 0.584); t.elbowOut = SIMD2(-2.172, -1.497)
            t.wrist = SIMD2(0.25, 0.1); t.curl = SIMD2(3.4, 1.6)
            t.headRoll = 0.11 + sin(clock * 0.9) * 0.02; t.headPitch = -0.06; e.gaze = SIMD2(0.5, 0.75); t.yaw = 0.18; t.headYaw = 0.05
        case .hips:
            for i in 0..<2 { Mascot.set(&t, i, Mascot.akimbo) }; t.armOut += SIMD2(repeating: breath * 0.01)
            t.wrist = SIMD2(repeating: 0.35); t.curl = SIMD2(repeating: 1.8); t.lean = -0.05; e.smile = max(e.smile, 0.5)
        case .behind:
            // Hands behind her back, leaning over a little to look at you.
            for i in 0..<2 { Mascot.set(&t, i, Mascot.clasped) }
            t.wrist = SIMD2(0.55, 0.75); t.curl = SIMD2(repeating: 1.5); t.lean = 0.10; t.headPitch -= 0.06; t.headRoll = 0.10 * sin(clock * 0.8); e.smile = max(e.smile, 0.4)
        case .own:
            let on = smooth(0, 0.5, time) * (1 - smooth(4.5, 5, time))
            switch nature {
            case .original:
                // Nods off on her feet, then starts awake.
                let nod = smooth(0.3, 3.0, time) * (1 - smooth(3.3, 3.45, time))
                t.headPitch = 0.44 * nod; t.lean += 0.08 * nod; t.headRoll = 0.10 * nod; e.lid = nod > 0.45 ? 1 : 0; e.wide = time > 3.35 && time < 4.2 ? 1 : 0
            case .blazer:
                // One hand on her hip, the other flicks a lazy salute.
                let flick = smooth(2.2, 2.5, time)
                Mascot.set(&t, 1, Mascot.pocket); t.wrist[1] = 0.3; t.curl[1] = 1.6
                Mascot.set(&t, 0, simd_mix([0.292, 1.143, 0.376, 2.391], [0.35, 1.30, 0.20, 1.55], SIMD4(repeating: flick)))
                t.curl[0] = 0.5; t.headRoll = 0.10; t.lean -= 0.03; e.smile = 0.6
            case .buns:
                // Cheeks in her hands, swaying.
                for i in 0..<2 { Mascot.set(&t, i, [0.464, -0.057, 2.306, 0.719]) }
                t.curl = SIMD2(repeating: 0.6); t.roll = sin(clock * 2.4) * 0.045; t.headRoll = sin(clock * 2.4) * 0.10; e.smile = 1; e.happy = true
            case .bob:
                // Both arms up and bouncing.
                let hop = abs(sin(time * 6.2))
                t.armOut = SIMD2(repeating: 2.45 + 0.15 * hop); t.elbowOut = SIMD2(repeating: 0.25); t.elbow = SIMD2(repeating: 0.1); t.armSwing = .zero; t.curl = SIMD2(repeating: 2.4)
                t.thigh = SIMD2(repeating: -0.30 * (1 - hop) * on); t.knee = SIMD2(repeating: 0.60 * (1 - hop) * on); t.tilt = 0; e.smile = 1; e.mouth = 0.5; k = 1 - exp(-16 * dt)
            case .pip:
                // One hand on her hip, a finger wagging: she knows something you do not.
                Mascot.set(&t, 1, Mascot.pocket); t.wrist[1] = 0.3; t.curl[1] = 1.6
                if let a = Habit.arms["wag"]?[0] { Mascot.set(&t, 0, a.lowHalf); t.palm[0] = a[4]; t.lift[0] = a[5]; t.wrist[0] = a[6] + sin(time * 7) * 0.24; t.curl[0] = a[7]; t.point[0] = 1 }
                t.headRoll = 0.08 + sin(time * 3.5) * 0.03; t.headPitch = -0.05; t.lean -= 0.02; e.smile = 0.7; e.gaze = SIMD2(0, 0)
            case .mira:
                // Gathers her hair, tosses it back over her shoulder, then a hand on each hip.
                let toss = smooth(1.2, 1.5, time), home = smooth(2.3, 3.0, time)
                Mascot.set(&t, 1, Mascot.akimbo); t.wrist[1] = 0.35; t.curl[1] = 1.8
                let gather = (Habit.arms["twirl"]?[0] ?? .zero)
                let flung = SIMD4<Float>(0.10, 1.05, 0.45, 0.95)
                Mascot.set(&t, 0, simd_mix(simd_mix(gather.lowHalf, flung, SIMD4(repeating: toss)), Mascot.akimbo, SIMD4(repeating: home)))
                t.palm[0] = gather[4] * (1 - toss); t.lift[0] = gather[5] * (1 - toss); t.wrist[0] = mix(gather[6], 0.35, toss); t.curl[0] = mix(mix(1.6, 0.5, toss), 1.8, home)
                let shake = toss * (1 - smooth(1.7, 2.3, time))
                t.headRoll = 0.08 * (1 - toss) - 0.12 * shake + 0.05 * home; t.headYaw += 0.10 * (1 - toss) - 0.22 * shake; t.headPitch -= 0.06 + 0.08 * shake
                e.lid = shake > 0.4 ? 1 : 0; e.smile = 0.6; k = 1 - exp(-13 * dt)
            case .ponytail:
                // Arms crossed, tapping one foot.
                Mascot.set(&t, 0, [0.492, 0.051, 0.437, -1.402]); Mascot.set(&t, 1, [0.347, 0.046, 0.395, -1.385])
                t.curl = SIMD2(repeating: 1.4); t.headPitch -= 0.05; t.lean = -0.03; t.tilt = 0.03; t.thigh = .zero; t.knee = SIMD2(0, 0.10 * max(0, sin(time * 9)))
            }
        case .habit:
            if habit.seated { restHands(&t); t.lean = 0.02 + breath * 0.008 }
            habit.shape(&t, &e, time: time, clock: clock, peek: smooth(0, 1, peek))
            if habit.seated { t.yaw = side * 0.5; t.headYaw -= side * 0.18 }
            if habit == .paper && peek > 0.5 { t.headYaw = max(-0.5, min(0.5, atan2(dx, 0.9) * 0.6)) - side * 0.3; e.gaze = SIMD2(Double((max(-1, min(1, dx * 1.4)) * 4).rounded() / 4), Double((max(-1, min(1, dy * 1.4)) * 4).rounded() / 4)) }
        case .yawn:
            // Breathe in slowly, hand up to her mouth, then let it all go.
            let up = smooth(0.15, 1.0, time) * (1 - smooth(2.3, 3.0, time)), open = smooth(0.55, 1.2, time) * (1 - smooth(2.0, 2.5, time))
            let rest: SIMD4<Float> = seated ? lap : [0, -0.07, 0.27, 0], arm = rest + (SIMD4<Float>(0.96, 0.03, 2.21, 1.14) - rest) * up
            t.armSwing = [rest[0], arm[0]]; t.armOut = [rest[1], arm[1]]; t.elbow = [rest[2], arm[2]]; t.elbowOut = [rest[3], mix(rest[3], arm[3], up * up * up)]   // turns in last, so the arm rises close to her
            if seated { t.yaw = side * 0.5 }
            t.headPitch = -0.16 * open + 0.10 * smooth(2.4, 3.0, time); t.headRoll = 0.07 * up; t.lean = -0.05 * open
            e.mouth = CGFloat((open * 1.7 * 5).rounded() / 5); e.lid = up > 0.35 ? 1 : 0
        case .dance:
            let b = time * Mascot.beat, sway = sin(b * .pi), bob = abs(sway), start = smooth(0, 1, b), done = smooth(18, 18.6, b)
            let on = start * (1 - done), raise = smooth(7.6, 8.6, b) * (1 - smooth(15.4, 16.2, b))
            // Step in place, one knee at a time.
            t.thigh = SIMD2(max(0, sway), max(0, -sway)) * -0.62 * on; t.knee = SIMD2(max(0, sway), max(0, -sway)) * 1.15 * on
            t.roll = sway * 0.075 * on; t.twist = sway * 0.14 * on; t.headRoll = -sway * 0.11 * on; t.headPitch = 0.05 * bob * on
            // First elbows in and hands bobbing, then arms up and waving side to side.
            t.armSwing = SIMD2(0.25 + sway * 0.35, 0.25 - sway * 0.35) * on * (1 - raise)
            t.elbow = SIMD2(repeating: 0.12 + 1.35 * on * (1 - raise))
            t.armOut = SIMD2(repeating: 0.05 + 0.13 * on) + SIMD2(repeating: 2.35 * raise) + SIMD2(-sway, sway) * 0.28 * raise
            t.elbowOut = SIMD2(repeating: 0.30 * raise)
            if b > 16 && b < 18 { t.armOut = SIMD2(repeating: 0.55); t.armSwing = .zero; t.elbow = SIMD2(repeating: 0.2) }
            // A tiny curtsy of a finish.
            t.headPitch += 0.16 * done; t.headRoll += 0.08 * done; t.armOut += SIMD2(repeating: 0.32 * done)
            e.smile = 0.6; e.happy = done > 0.5
            k = 1 - exp(-14 * dt)
        case .routine: e.smile = 0.6; routine?.show(step, &e)
        case .idle: break
        }
        joining = max(0, min(1, joining + (mode == .routine ? dt / 0.5 : -dt / 0.4)))
        if joining == 0 && mode != .routine { routine = nil }

        crouch *= exp(-5 * dt)
        happy = max(0, happy - dt); surprise = max(0, surprise - dt); talk = max(0, talk - dt)
        if happy > 0 {
            t.headRoll = sin(clock * 5) * 0.12; t.headPitch = 0.1; if !seated { t.armOut = SIMD2(repeating: 0.06) }
            e.happy = true; e.smile = 1
        }
        blink -= dt
        if blink < -0.12 { blink = .random(in: 1.8...5) }
        if blink < 0 && surprise <= 0 { e.lid = 1 }
        if surprise > 0 || mode == .held || mode == .fall { e.wide = 1; e.mouth = max(e.mouth, 0.35) }
        if talk > 0 && mode != .stretch && mode != .yawn { e.mouth = sin(clock * 17) > 0 ? 0.55 : 0.1 }
        pose.ease(to: t, k)
        let hurry: Float = mode == .held || mode == .fall ? 3.5 : 1.15
        // Floor or chair is settled while she stands, so changing from one to the other means getting up first.
        if seat == 0 { perch = seated && onChair ? 1 : 0 }
        let settled = seated && perch == (onChair ? 1 : 0), wanted = perch == 1 && (settled || seat > 0.02) && mode != .held && mode != .fall
        chairIn = max(0, min(1, chairIn + (wanted ? 2.6 : mode == .held || mode == .fall ? -9 : -3.5) * dt))
        let down = settled && (perch == 0 || chairIn > 0.95)
        seat = max(0, min(1, seat + (down ? 1.15 : -hurry) * dt))

        // Swinging from the pointer, like a pendulum hung at the head.
        let vx = dt > 0 ? Float(feet.x - lastFeet.x) / h / dt : 0
        let pull = mode == .held ? max(-0.42, min(0.42, -vx * 0.12)) : 0
        swingSpeed += ((pull - swing) * 70 - swingSpeed * 7) * dt
        swing += swingSpeed * dt

        let yaw = pose.yaw + spin
        lastFeet = feet
        trail.toss = mode == .own && nature == .mira ? smooth(1.2, 1.4, time) * (1 - smooth(1.65, 1.95, time)) : 0
        trail.follow(stage.body, at: V3(Float(feet.x) / h, Float(feet.y) / h, 0), clock: clock, dt: dt)

        frameTime = dt; apply(yaw)
        if e != face { face = e; stage.body.show(e) }
    }

    private let euler = SCNNode()
    private var frameTime: Float = 0
    /// Breathing out in a sigh.
    var sighing: Bool { mode == .habit && habit == .sigh && time > 1.4 && time < 2.4 }
    private func restHands(_ t: inout Pose) {
        // Hands stay by her sides until there is a lap to rest them in.
        let down = onChair ? smooth(0.25, 0.85, seat) : 1, a = SIMD4<Float>(0.05, -0.05, 0.26, 0) * (1 - down) + lap * down
        t.armSwing = SIMD2(repeating: a[0]); t.armOut = SIMD2(repeating: a[1]); t.elbow = SIMD2(repeating: a[2]); t.elbowOut = SIMD2(repeating: a[3])
        if onChair { t.palm = SIMD2(repeating: -1.3 * down); t.lift = SIMD2(repeating: 0.2 * down); t.wrist = SIMD2(repeating: 0.3 * down) }
    }
    private func apply(_ yaw: Float) {
        let b = stage.body
        // Kneeling folds her shins under her; the skirt follows her thighs and keeps them covered.
        let sit = smooth(0, 1, seat), rise = sin(.pi * sit)
        let bend = crouch * (1 - sit)
        let floor = 1 - perch, tuck = smooth(0.6, 1, sit) * floor   // on a chair her shins hang down and her feet stay as they are
        let thigh = (pose.thigh - SIMD2(repeating: bend * 0.75)) * (1 - sit) + SIMD2(repeating: mix(-1.24, -1.50, perch)) * sit
        let knee = (pose.knee + SIMD2(repeating: bend * 1.5)) * (1 - sit) + (SIMD2(repeating: mix(2.81, 1.50, perch)) + pose.knee * perch) * sit
        // Stand on whichever sole is lower.
        var lift: Float = 0
        if mode != .held || sit > 0 {
            let drop = (0..<2).map { 0.14 * cos(thigh[$0]) + 0.15 * cos(thigh[$0] + knee[$0]) }
            lift = (max(drop[0], drop[1]) - 0.29 - 0.055 * tuck) * (mode == .held ? sit : 1)
        }
        // On a chair her thighs lie level from the hip itself, which is higher and further forward than where her legs hang under the skirt.
        let onSeat = sit * perch, forward = V3(0, 0.097, 0.108) * onSeat
        lift -= forward.y
        for i in 0..<2 { b.thigh[i].simdPosition = b.hipsAt[i] + forward }
        let q = simd_quatf(angle: swing + pose.roll, axis: V3(0, 0, 1)) * simd_quatf(angle: yaw, axis: V3(0, 1, 0))
        let hang = V3(0, 0.85, 0), swingOnly = simd_quatf(angle: swing, axis: V3(0, 0, 1))
        b.root.simdOrientation = q
        b.root.simdPosition = hang - swingOnly.act(hang) + V3(0, lift, 0) + q.act(V3(0, 0, -Chair.back * onSeat))
        let tilt = pose.tilt * (1 - sit)
        func turned(_ x: Float, _ y: Float, _ z: Float) -> simd_quatf { euler.simdEulerAngles = V3(x, y, z); return euler.simdOrientation }
        var s = Stance()
        s.place = b.root.simdPosition; s.turn = q
        s.hips = turned(0, -pose.twist, tilt)
        // Her back and neck share each bend between two joints.
        let back = turned(pose.lean + crouch * 0.35 + rise * 0.22, pose.twist * 2, -tilt * 1.5), look = turned(pose.headPitch - pose.lean * 0.5, pose.headYaw, pose.headRoll)
        s.waist = Body.part(back, 0.5); s.chest = s.waist.inverse * back
        s.neck = Body.part(look, 0.4); s.head = s.neck.inverse * look
        for i in 0..<2 {
            let side: Float = i == 0 ? -1 : 1, out = pose.armOut[i] + crouch * 0.4
            s.limbs[i] = turned(-pose.armSwing[i], 0, side * out)
            s.collar[i] = simd_quatf(angle: side * 0.38 * smooth(0.4, 2.6, out), axis: V3(0, 0, 1))   // shoulders rise with raised arms
            s.limbs[2 + i] = turned(-pose.elbow[i], 0, side * pose.elbowOut[i])
            s.limbs[4 + i] = simd_quatf(angle: side * pose.palm[i], axis: V3(0, 1, 0)) * turned(-pose.lift[i], 0, side * pose.wrist[i])
            let inward = -side * 0.022 * (1 - sit)   // ankles a little closer than hips
            s.limbs[6 + i] = turned(thigh[i], 0, inward - tilt)
            s.limbs[8 + i] = turned(knee[i], 0, 0)
            s.limbs[10 + i] = turned((mode == .held && sit == 0 ? 0.35 : -(thigh[i] + knee[i]) * mix(0.85, 0.5, perch * sit)) * (1 - tuck) + 1.38 * tuck, 0, -inward)
        }
        let push = 0.13 * (1 - 0.16 * sit)   // far enough forward to clear her knees
        for f in b.foot { f.simdScale = V3(0.86, 1 - 0.42 * sit * floor, 0.95 - 0.60 * sit * floor) }   // tucked away under the skirt
        var skirt = V3(-sin(thigh[0]) * push, -sin(thigh[1]) * push, trail.locks[5].x * 0.25)
        s.skirt = skirt; s.fingers = Stance.easy(1 - 0.6 * sit)
        for i in 0..<2 { for f in 0..<4 { s.fingers[i * 6 + f] *= pose.curl[i] * (f == 0 ? 1 - pose.point[i] : 1) } }
        // Pointing out of a fist: the thumb lies over the closed fingers, so the raised one is plainly her index finger.
        for i in 0..<2 {
            let fold = pose.point[i] * smooth(2.8, 3.5, pose.curl[i]), side: Float = i == 0 ? -1 : 1; if fold <= 0 { continue }
            for (k, turn) in Habit.thumb.enumerated() { s.fingers[i * 6 + 4 + k] = simd_mix(s.fingers[i * 6 + 4 + k], turned(turn.x, side * turn.y, side * turn.z).vector, SIMD4(repeating: fold)) }
        }
        if let routine, joining > 0 {
            s = s.mixed(routine.at(step), smooth(0, 1, joining))
            skirt = s.skirt + V3(0, 0, trail.locks[5].x * 0.25 * joining)
        }
        b.hold(s, grounded: mode != .held && mode != .fall && sit * floor < 0.3)
        b.setFingers(s.fingers)
        b.root.simdPosition *= b.size
        b.setSkirt(skirt, lap: sit * floor, chair: onSeat)
        stage.chair.place(here: chairIn, sit: sit, yaw: side * 0.5, size: b.size)
        stage.props.dial = countdown.map { Float($0.left(now()) / $0.length) }; stage.props.now = now()
        stage.props.place(mode == .habit ? habit : nil, body: b, time: time, clock: clock, yaw: habit.seated ? side * 0.5 : yaw, dt: frameTime)
        b.setHair(trail.locks); b.setTie(trail.tie)
        stage.shadow.simdPosition = V3(joining > 0 ? b.root.simdPosition.x * joining : 0, -Float(feet.y - area.minY) / Float(height) - 0.036, -0.6)
        stage.shadow.opacity = CGFloat(max(0, 1 - Float(feet.y - area.minY) / Float(height) * 1.4))
    }
}
