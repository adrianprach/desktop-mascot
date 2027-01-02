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

extension Gender {
    /// The movements that can be asked for. A companion has no hips or hands to put anywhere.
    func does(_ m: Mode) -> Bool { self != .companion || ![.think, .hips, .behind].contains(m) }
}

enum Mode: String { case idle, walk, held, fall, wave, stretch, spin, sulk, sleep, sit, chair, yawn, dance, routine, bow, think, hips, behind, own, habit, leap, hang, ledge, dash, poke }

/// What she is doing and where: the deciding, the same for everyone. How a person looks doing it is worked out here too; a companion is told the `Moment` and does its own.
/// Positions are screen points; other lengths and speeds are in body heights.
final class Mascot {
    let stage: Stage
    private var lines: Look.Lines { stage.style.nature.lines }
    var height: CGFloat = 280
    var chatty = true
    /// Stays where she is while she is being customised.
    var posing = false { didSet { if posing && ![.held, .fall].contains(mode) { enter(.idle) }; quiet = 0 } }
    private(set) var mode = Mode.idle
    var feet = CGPoint.zero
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
    /// How she knows what you are doing. Nil unless you turned it on.
    var sight: (() -> Sight)? { didSet { if sight == nil { attend() } } }
    var attention = Attention(), doing: Activity?, listening = false, remarked: [Activity: Date] = [:]
    var studied: Float = 0, resting: Float = 0   // seconds at the desk while you work, and left of her break from it
    /// Whether social media is in front, asked every few seconds. Nil unless you turned it on.
    var feed: (() -> Feed)? { didSet { if feed == nil { scroll = Scroll(); scolding = false } } }
    var scroll = Scroll(), scolding = false
    /// Where the windows are, looking again at the one she is on. Nil when she is to stay off them.
    var panes: ((Int?) -> [Pane])? { didSet { if panes == nil && aloft { comeDown() } } }
    /// The window she is on or on her way to, how far along its edge, and the height of that edge.
    var grip: (id: Int, x: CGFloat, y: CGFloat)?
    /// The button she is running to or pressing, and what to do as she touches it.
    private(set) var aim: Poke?
    /// The ways she may choose from, and the last one, so it is not the same twice running.
    var tricks = Poke.Trick.allCases, lastTrick: Poke.Trick?
    /// The ball while she has it or it flies, and the steps she is on.
    private(set) var ball: (at: CGPoint, turn: CGFloat, seen: CGFloat)?
    var stairs: [(at: CGPoint, out: CGFloat)] { mode == .poke ? aim?.stairs(time) ?? [] : [] }
    var portals: [(at: CGPoint, out: CGFloat)] { mode == .poke ? aim?.portals(time) ?? [] : [] }
    /// The side of a portal she still shows on.
    var cut: (x: CGFloat, side: CGFloat)? { mode == .poke ? aim?.cut(time) : nil }
    private var pace: Float = 5   // how fast she runs to a button, in body heights a second
    /// The last button she pressed before you did, so she does not come back for it.
    var eager: (spot: CGPoint, at: Date)?
    var onPoke: () -> Void = {}, onKick: () -> Void = {}
    private var lag: CGFloat = 0, vaults = false, hold: Float = 0   // up from hanging, and how firmly her hands are on the edge
    private var wantsUp = false, dropped = false, hopped = false, later: (() -> Void)?
    private var phonesOn: Float = 0
    private var senseIn: Float = 7, peek: Float = 0   // and how far she has lowered her newspaper to look at you

    private(set) var time: Float = 0
    private var clock: Float = 0, quiet: Float = 0, stride: Float = 0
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
        if ![.walk, .leap, .hang, .ledge].contains(m) { grip = nil }
        if ![.dash, .poke].contains(m) { aim = nil }
        if m == .ledge { onChair = true; restFor = .random(in: 40...100); if !aloft { side = pointer.x < feet.x ? -1 : 1 }; vaults = mode == .hang; lag = feet.y - (grip?.y ?? feet.y) }
        if m == .leap { side = pointer.x < feet.x ? -1 : 1 }   // the way she will turn once she is up
        // Neither a yawn nor nodding off makes her get up.
        if (m == .sit || m == .chair) && (!seated || onChair != (m == .chair)) { onChair = m == .chair; restFor = .random(in: 14...30); yawnIn = .random(in: 6...20); habitIn = .random(in: 5...12); side = pointer.x < feet.x ? -1 : 1 }
        if m != .yawn && !(m == .sleep && seated) && !(m == .habit && habit.seated) { seated = m == .sit || m == .chair || m == .ledge }
        mode = m; time = 0; spin = 0
    }
    private var nature: Look { stage.style.nature }
    /// The little habits that come unasked. Hair to twirl and nails to check are left to the women.
    var habits: [Habit] { Habit.little.filter { $0.suits(stage.style.gender) } }
    private var tall: CGFloat { CGFloat(stage.style.height.scale) }
    /// How far her head has come down, in body heights.
    var sunk: CGFloat { stage.companion.map { mode == .ledge ? 0 : $0.sunk(smooth(0, 1, seat), raised: perch > 0.5) } ?? CGFloat(mix(0.30, 0.227, perch) * smooth(0, 1, seat)) * tall }
    /// The middle of her head when she stands.
    var brow: CGFloat { stage.being.brow }
    /// Where they doze off: people on the chair, companions down on the floor.
    private var bed: Mode { stage.companion == nil ? .chair : .sit }
    private var sitting: Mode { !seated ? .idle : onChair ? .chair : .sit }
    func say(_ lines: [String], always: Bool = false) {
        guard always || (chatty && !hushed) else { return }
        let line = lines.randomElement()!
        talk = min(1.6, 0.4 + Float(line.count) * 0.04)
        onSay(line)
    }

    // MARK: Touch

    func overHead(_ p: CGPoint) -> Bool {
        if let c = stage.companion { return hypot(p.x - feet.x, p.y - feet.y - (brow - sunk) * height) < c.girth * height }
        return hypot(p.x - feet.x, p.y - feet.y - (brow - sunk) * height) < 0.125 * height
    }
    func over(_ p: CGPoint) -> Bool {
        if let c = stage.companion { return overHead(p) || (abs(p.x - feet.x) < c.girth * height && p.y > feet.y && p.y < feet.y + (brow - sunk) * height) }
        let x = abs(p.x - feet.x) / height / tall, y = (p.y - feet.y) / height
        let hem = 0.33 * tall - sunk
        return overHead(p) || (y > 0 && y <= hem && x < 0.105) || (y > hem && y < 0.76 * tall - sunk && x < 0.165)
    }
    func press(_ p: CGPoint) { if over(p) { pressed = p } }
    func drag(_ p: CGPoint) {
        guard let from = pressed, mode != .held, hypot(p.x - from.x, p.y - from.y) > 6 else { return }
        enter(.held); quiet = 0; happy = 0; later = nil; wantsUp = false
        say(lines.held)
    }
    func release() {
        guard pressed != nil else { return }
        pressed = nil
        guard mode == .held else { poke(); return }
        // Let go of with a window's edge behind her, she sits down on it.
        if let l = ledges().first(where: { fits($0) && $0.holds(feet.x) && feet.y <= $0.y && feet.y > $0.y - 0.5 * height }) { settle(l) } else { fall = 0; dropped = true; hopped = false; enter(.fall) }
    }
    private func settle(_ l: Ledge) { grip = (l.id, feet.x - l.left, l.y); enter(.ledge) }
    /// Hop off the window, and then do what was asked.
    func comeDown(_ then: (() -> Void)? = nil) { later = then; dropped = false; hopped = true; fall = mode == .ledge ? 1.3 : 0; enter(.fall) }
    func cheer() { happy = 2 }
    /// Asked for from the menu: she stands up first.
    func askUp() {
        guard mode != .held && mode != .fall else { return }
        quiet = 0; if aloft { comeDown() } else { enter(.idle); wantsUp = true }
    }
    private func wake() { quiet = 0; enter(.idle); surprise = 0.4; say(lines.woken) }
    private func poke() {
        quiet = 0
        if mode == .sleep { wake(); return }
        if mode == .sulk || mode == .fall { return }
        pokes += 1
        if pokes >= 4 { pokes = 0; perform(.sulk); say(lines.sulk); return }
        hop(1.5)
        say(lines.poke)
    }
    /// A little jump. From a window's edge it is higher, so she comes down on it again.
    private func hop(_ speed: Float) { dropped = mode == .ledge; hopped = dropped; surprise = 0.7; fall = dropped ? 2.4 : speed; enter(.fall) }
    private func pat() {
        quiet = 0
        if mode == .sleep { wake(); return }
        if mode == .sulk && time < 2 { return }
        if ![.idle, .fall, .sit, .chair, .leap, .hang, .ledge].contains(mode) { enter(sitting) }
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
        quiet = 0; hop(1.3)
        say(lines.hello)
    }
    /// Change one thing about her on the spot, while she is being customised.
    func wear(_ style: Style) { stage.wear(style); stage.being.show(face); quiet = 0 }
    func perform(_ m: Mode) { if aloft { comeDown { [unowned self] in enter(m) } } else { enter(m) } }
    /// Start a habit. Those on the chair wait until she sits.
    func perform(_ h: Habit) {
        guard mode != .held && mode != .fall else { return }
        if aloft { comeDown { [unowned self] in perform(h) }; return }
        if h.seated && !(seated && onChair && seat >= 1) { let fresh = !seated; enter(.chair); if fresh && h == .popcorn { side = feet.x > area.midX ? -1 : 1 }; restFor = 30; yawnIn = 30; next = h } else { habit = h; enter(.habit) }
    }
    func ask(_ h: Habit) {
        quiet = 0; perform(h)
        if h == .clock && countdown == nil { say(["It's \(now().formatted(date: .omitted, time: .shortened))."], always: true) }
    }
    /// A request from the menu. She finishes falling or being carried first.
    func ask(_ m: Mode) {
        guard mode != .held && mode != .fall else { return }
        quiet = 0
        if aloft { comeDown { [unowned self] in ask(m) }; return }
        if m == .dance, stage.companion == nil, let r = borrow(false) { perform(r); return }
        enter(seated && m == sitting ? .idle : m)
    }
    /// Dance along to a motion file, once it has been read.
    func perform(_ r: Routine) {
        guard mode != .held && mode != .fall && stage.companion == nil else { return }   // they are made for people
        if aloft { comeDown { [unowned self] in perform(r) }; return }
        quiet = 0; routine = r; step = 0; joining = 0
        enter(.routine)
    }
    func walk(to x: CGFloat) { goal = x; grip = nil; enter(.walk) }
    /// Run to a button and press it.
    func dash(to spot: CGPoint, minimise: Bool = false, early: Bool = false) {
        let tops = tricks.contains(.windows) ? ledges().filter(fits) : []
        func way(_ t: Poke.Trick) -> Poke? { Poke(t, spot, from: feet, over: tops, arm: stage.being.arm, height: height, area: area) }
        // With several windows on the way, over them is often the best way.
        let over: [Poke.Trick] = lastTrick != .windows && tricks.contains(.windows) && (way(.windows)?.legs.count ?? 0) > 2 && Bool.random() ? [.windows] : []
        // On her way already, she keeps to what she had in mind.
        let ways = (aim.map { [$0.trick] } ?? []) + over + tricks.filter { $0 != lastTrick }.shuffled() + tricks + [.flip]
        guard var p = ways.lazy.compactMap(way).first else { return }
        lastTrick = p.trick
        // Any run takes under half a second, however wide the screen.
        let fast = max(5, Float(abs(p.launch - feet.x) / height) / 0.42); pace = mode == .dash ? max(pace, fast) : fast
        quiet = 0; p.minimise = minimise; p.early = early; aim = p; goal = p.launch; enter(.dash)
    }
    /// Off a window's edge without coming down first. False if there is no way from here.
    func spring(to spot: CGPoint, minimise: Bool, early: Bool) -> Bool {
        guard let g = grip else { return false }
        let mine = [Poke.Trick.windows, .portal].filter(tricks.contains), tops = ledges().filter { fits($0) && $0.id != g.id }
        for t in mine.filter({ $0 != lastTrick }).shuffled() + mine {
            guard var p = Poke(t, spot, from: feet, on: g.y, over: tops, arm: stage.being.arm, height: height, area: area) else { continue }
            lastTrick = t; quiet = 0; p.minimise = minimise; p.early = early; aim = p; enter(.poke)
            return true
        }
        return false
    }
    /// You clicked while she was on her way. Still running, she can aim for the very spot.
    func sure(at spot: CGPoint, minimise: Bool) {
        if mode == .dash { dash(to: spot, minimise: minimise) } else { aim?.minimise = minimise; aim?.early = false }
    }
    private var touch: Float { aim?.touch ?? 0 }
    /// Where her press has got to: from the crouch to her finger on the button.
    private var move: (feet: CGPoint, facing: Float, flip: Float, stage: Poke.Stage)? { mode == .poke ? aim?.at(time) : nil }
    /// Where the hand nearer to you is on screen.
    private var hand: CGPoint {
        let i = (aim?.facing ?? 1) > 0 ? 0 : 1, p: V3
        if let c = stage.companion { p = c.joints[i == 0 ? "pawL" : "pawR"]!.simdWorldPosition } else {
            let b = stage.body, h = b.hand[i].simdWorldPosition; p = h + simd_normalize(h - b.foreArm[i].simdWorldPosition) * 0.09 * b.size
        }
        return CGPoint(x: feet.x + CGFloat(p.x) * height, y: feet.y + CGFloat(p.y) * height)
    }
    /// How far round a flip she is.
    var flip: Float { move?.flip ?? 0 }

    /// Into the nearest corner, and down on the floor out of the way.
    private func tuck() {
        let edge = 0.25 * height, left = area.minX + edge, right = area.maxX - edge, corner = feet.x - left < right - feet.x ? left : right
        if abs(feet.x - corner) > 4 { walk(to: corner) } else { enter(.sit); side = corner == left ? 1 : -1 }
    }
    private func or(_ m: Mode) -> Mode { stage.style.gender.does(m) ? m : .own }
    private func chooseNext() {
        nextMove = 4 + Float.random(in: 0...7)
        if late && Int.random(in: 0..<5) == 0 { enter(.yawn); return }
        if countdown?.kind == .timer && Int.random(in: 0..<3) == 0 { perform(Habit.clock); return }
        if quiet > 300 { enter(bed); yawnIn = 3; return }   // and then she nods off
        if panes != nil && Int.random(in: 0..<7) == 0 && climb() { return }
        if listening { switch Int.random(in: 0..<10) { case 0..<5: perform(Habit.listen); return; case 5: if stage.companion == nil, let r = borrow(true) { perform(r) } else { enter(.dance) }; return; default: break } }
        switch Int.random(in: 0..<30) {
        case 0: enter(.wave)
        case 1: enter(.stretch)
        case 2: enter(.spin)
        case 3, 4: enter(.sit); if talk <= 0 && Int.random(in: 0..<3) == 0 { say(lines.sit) }
        case 5: enter(.yawn)
        case 14: enter(or(.think))
        case 15: enter(or(.hips))
        case 16: enter(or(.behind))
        case 19: enter(.own)
        case 17, 18: enter(.chair); if talk <= 0 && Int.random(in: 0..<3) == 0 { say(lines.chair) }
        case 20...27: perform(habits.filter { !$0.seated || Int.random(in: 0..<3) == 0 }.randomElement()!)
        case 6: if stage.companion == nil, let r = borrow(true) { let q = quiet; perform(r); quiet = q } else { enter(.dance) }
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
        if focusing || doing != nil { quiet = min(quiet, 60) }   // working is not being left alone
        senseIn -= dt
        if senseIn <= 0 { senseIn = 5; if let s = senses?() { notice(s) }; if sight != nil { attend() }; if let f = feed?() { mind(f) } }
        move(dt); watch(); pace(dt)
        animate(dt)
        let holding = hand; ball = mode == .poke ? aim?.ball(time, hand: holding) : nil
    }

    private func move(_ dt: Float) {
        let h = height
        let air = mode == .held || mode == .fall || mode == .poke || aloft
        if !air {
            // The floor moves when the Dock or display changes.
            if feet.y > area.minY + 1 { fall = 0; enter(.fall) } else { feet.y = area.minY }
            feet.x = min(max(feet.x, area.minX + 0.2 * h), area.maxX - 0.2 * h)
        }
        switch mode {
        case .idle:
            if time > 1.5 && happy <= 0 && !posing {
                if hushed { tuck(); return }
                if let h = task { perform(h.desk ? .study : h); return }
            }
            if wantsUp && seat == 0 { wantsUp = false; if !climb() { say(["There's no window I can climb."], always: true) }; return }
            if time > nextMove && happy <= 0 && !posing { chooseNext() }
            nextLine -= dt
            if nextLine <= 0 && !focusing && doing != .watching { say(lines.idle); nextLine = .random(in: 120...260) }
            if time > 6 { pokes = 0 }
        case .walk:
            let gap = goal - feet.x, step = CGFloat(gait.speed * dt) * h
            if abs(gap) <= step { feet.x = goal; enter(grip == nil ? .idle : .leap) } else { feet.x += gap > 0 ? step : -step }
        case .dash:
            guard seat == 0 else { return }   // up from the chair first
            let gap = goal - feet.x, step = CGFloat(pace * dt) * h
            if abs(gap) <= step { feet.x = goal; enter(.poke) } else { feet.x += gap > 0 ? step : -step }
        case .poke:
            guard let a = aim else { enter(.idle); return }
            let now = a.at(time), was = a.at(max(0, time - dt))
            feet = now.feet
            if now.stage == .crouch { crouch = max(crouch, 0.6 * smooth(0, Poke.wind, time)) }
            if now.stage == .kick && was.stage != .kick { onKick() }
            if time >= touch && time - dt < touch { if a.early { eager = (a.spot, self.now()) }; onPoke(); if !a.early && talk <= 0 && Int.random(in: 0..<3) == 0 { say(nature.shutting) } }
            if time > touch + a.after { if a.jump > 0 { fall = 0; hopped = true; dropped = false; enter(.fall) } else { enter(.idle) } }
        case .held:
            let k = CGFloat(1 - exp(-18 * dt))
            feet.x += (pointer.x - feet.x) * k
            feet.y += (pointer.y - (brow + 0.01) * h - feet.y) * k
        case .fall:
            fall -= 7 * dt
            let from = feet.y; feet.y += CGFloat(fall * dt) * h
            if dropped && fall < 0, let l = caught(from: from, to: feet.y) { crouch = min(1, abs(fall) * 0.28); settle(l); return }
            feet.x = min(max(feet.x, area.minX + 0.2 * h), area.maxX - 0.2 * h)
            if feet.y <= area.minY {
                feet.y = area.minY
                crouch = min(1, abs(fall) * 0.28)
                if fall < -2.2 && talk <= 0 && !hopped { say(lines.landed) }
                dropped = false; hopped = false; enter(.idle)
                if let then = later { later = nil; then() }
            }
        case .wave: if time > 2.4 { enter(.idle) }
        case .stretch: if time > 3 { enter(.idle) }
        case .spin:
            spin = 2 * .pi * smooth(0, 1.1, time)
            if time > 1.3 { enter(.idle) }
        case .sulk: if time > (scolding ? 60 : 6) { scolding = false; enter(.idle) }
        case .bow: if time > 2.6 { enter(.idle) }
        case .own: if time > 5 { enter(.idle) }
        case .habit: if time > habit.length && !(habit == .clock && lastMoments) { if let h = task, habit.desk || habit == h { perform(h) } else { enter(sitting) } }
        case .think, .hips, .behind: if time > 7 { enter(.idle) }
        case .sit, .chair:
            if let h = next { if seat >= 1 { perform(h) }; return }
            if hushed { if onChair { enter(.idle) } else { restFor = 5; yawnIn = 5 }; return }
            if let h = task, time > (h == .popcorn ? 0.5 : 2), happy <= 0 { perform(h.desk ? .study : h); return }
            restFor -= dt; yawnIn -= dt; if onChair { habitIn -= dt }
            if habitIn <= 0 && onChair && seat >= 1 && happy <= 0 && quiet < 300 && restFor > 1 { habitIn = .random(in: 8...16); perform(habits.filter(\.seated).randomElement()!); return }
            if happy > 0 { restFor = max(restFor, 3) }
            if yawnIn <= 0 && happy <= 0 { yawnIn = 60; enter(.yawn) } else if restFor <= 0 { enter(.idle) }
        case .yawn:
            if time > 3.4 {
                if quiet > 300 { if seated && onChair == (bed == .chair) { enter(.sleep) } else { enter(bed); yawnIn = 3 }; return }   // she only nods off on the chair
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
        case .leap:
            guard follow(), let g = grip else { fall = 0; hopped = true; enter(.fall); return }
            // Crouch, then up to where her hands reach the edge, or straight onto a low one.
            let low = g.y - area.minY < 1.3 * h, up = low ? g.y : g.y - (hands - catching) * h, wind: Float = 0.35, flight = 0.35 + 0.16 * min(4, Float((up - area.minY) / h)), t = max(0, min(1, (time - wind) / flight))
            crouch = max(crouch, 0.75 * smooth(0, wind, time) * (t > 0 ? 0 : 1))
            feet.y = area.minY + (up - area.minY) * CGFloat(sin(t * .pi / 2)) + (low ? CGFloat(sin(t * .pi)) * 0.18 * h : 0)
            if t >= 1 { enter(low ? .ledge : .hang) }
        case .hang:
            guard follow(), let g = grip else { fall = 0; hopped = true; enter(.fall); return }
            feet.y = g.y - (hands - catching) * h   // her hands stay on the edge and the rest of her moves
            let sits = fits(Ledge(id: g.id, left: 0, y: g.y, spans: []))
            if sits && time > 2.9 { enter(.ledge) } else if time > 6.4 { comeDown() }
        case .ledge:
            guard follow(), let g = grip else { fall = 0; surprise = 0.7; hopped = false; dropped = false; enter(.fall); return }
            // Up from hanging, her hips are level with the edge already: they stay there while she turns round and her legs fold.
            let sat = CGFloat(smooth(0, 1, seat))
            if !vaults { lag *= CGFloat(exp(-7 * dt)) }
            feet.y = g.y - rest * sat + lag * (vaults ? 1 - sat : 1)
            restFor -= dt
            if hushed || task != nil || (restFor <= 0 && happy <= 0) { comeDown(); return }
            if time > 4 && time - dt <= 4 && talk <= 0 && Int.random(in: 0..<3) == 0 { say(nature.upHigh) }
        }
    }
    /// How high her hands are over her feet, in body heights.
    private var hands: CGFloat { stage.being.holdsAt(pull) }
    /// She takes hold with bent arms, and then her weight pulls them straight.
    private var catching: CGFloat { guard stage.companion == nil else { return 0 }; let t = mode == .hang ? time : 0; return CGFloat(0.06 * exp(-6 * t) * cos(9 * t)) }

    /// Hanging with straight arms (0), chin over the edge (1), or held up on straight arms (2).
    private var pull: Float {
        guard let g = grip else { return 0 }
        if fits(Ledge(id: g.id, left: 0, y: g.y, spans: [])) { return smooth(1.1, 1.9, time) + smooth(2.0, 2.75, time) }
        let most = max(0, min(1, Float((area.maxY - g.y) / height) / 0.22))   // no higher than there is room for
        return most * (smooth(1.0, 1.7, time) * (1 - smooth(2.4, 3.0, time)) + smooth(3.4, 4.1, time) * (1 - smooth(5.2, 5.8, time)))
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
        case .rei: (0.31, 4.6, 0.41)
        case .sora: (0.33, 4.6, 0.44)
        case .zephyr: (0.38, 5.0, 0.47)
        case .kaelen: (0.30, 4.2, 0.44)
        case .damian: (0.36, 4.8, 0.46)
        case .bram: stage.companion?.gait ?? (0.30, 5.0, 0.40)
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

    /// One frame, on whichever body is on screen.
    private func animate(_ dt: Float) {
        if let c = stage.companion { move(c, dt); return }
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
            case .rei:   // slouching, hands in the pockets of that coat
                for i in 0..<2 { Mascot.set(&t, i, Mascot.pocket) }; t.wrist = SIMD2(repeating: 0.3); t.curl = SIMD2(repeating: 1.6); t.lean += 0.05
            case .sora: t.tilt *= 0.5; t.thigh *= 0.4; t.knee *= 0.4; t.lean -= 0.02   // still and upright
            case .zephyr: t.tilt = 0; t.thigh = .zero; t.knee = .zero; t.armOut += SIMD2(repeating: 0.13); t.lean -= 0.05; t.curl = SIMD2(repeating: 1.7)   // planted, chest out, ready for a portrait
            case .kaelen:   // all his weight on one leg, a hand in his pocket
                Mascot.set(&t, 0, Mascot.pocket); t.wrist[0] = 0.3; t.curl[0] = 1.6; t.tilt *= 1.2; t.lean -= 0.03
            case .damian: t.tilt *= 0.65; t.thigh *= 0.4; t.knee *= 0.4; t.lean -= 0.03   // squared up, shoulders back
            case .bram: break
            case .ponytail: t.tilt *= 0.72; t.thigh *= 0.5; t.knee *= 0.5; t.elbow -= SIMD2(repeating: 0.12); t.lean -= 0.02   // straight as a ruler
            }
        }

        if [.idle, .wave, .sit, .chair, .ledge, .think, .hips, .behind, .own, .habit].contains(mode) {
            // Eyes first, then head, then shoulders follow the pointer.
            let turn = atan2(dx, 0.9)
            t.headYaw = max(-0.55, min(0.55, turn * 0.6)); t.yaw = max(-0.45, min(0.45, turn * 0.32))
            t.headYaw -= t.yaw * 0.4
            t.headPitch = max(-0.35, min(0.3, -dy * 0.35))
            t.headRoll = sin(clock * 0.7) * 0.03
            if !seated { t.headPitch += nature == .original ? 0.04 : nature == .ponytail ? -0.04 : nature == .mira || nature == .zephyr ? -0.07 : nature == .rei ? 0.05 : 0; t.headRoll += nature == .buns ? 0.05 : nature == .blazer || nature == .kaelen ? -0.05 : 0 }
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
            case .original, .bram: break
            case .blazer:   // strolling, hands on her hips
                for i in 0..<2 { Mascot.set(&t, i, Mascot.pocket) }
                t.wrist = SIMD2(repeating: 0.3); t.curl = SIMD2(repeating: 1.6); t.lean = -0.03; t.twist = s * 0.10; t.headPitch -= 0.04
            case .buns: t.armSwing *= 0.45; t.elbow = SIMD2(repeating: 0.55); t.headRoll = s * 0.06; t.lean = 0.06   // small soft steps
            case .bob: t.armSwing *= 1.7; t.elbow = SIMD2(repeating: 0.85); t.knee += SIMD2(repeating: 0.10); t.lean = 0.09; t.roll = s * 0.03; e.smile = 0.5   // half running already
            case .pip: t.armSwing *= 1.35; t.elbow = SIMD2(repeating: 0.45); t.headRoll = s * 0.05; t.lean = 0.02; t.headPitch -= 0.05; e.smile = 0.4   // a bit of a skip
            case .mira:   // in no hurry, hands behind her back, nose in the air
                for i in 0..<2 { Mascot.set(&t, i, Mascot.clasped) }
                t.wrist = SIMD2(0.55, 0.75); t.curl = SIMD2(repeating: 1.5); t.lean = -0.02; t.twist = s * 0.05; t.headPitch = -0.07; e.smile = 0.3
            case .rei:   // head down, hands in his pockets
                for i in 0..<2 { Mascot.set(&t, i, Mascot.pocket) }; t.wrist = SIMD2(repeating: 0.3); t.curl = SIMD2(repeating: 1.6); t.lean = 0.07; t.headPitch += 0.06
            case .sora:   // a stroll, one hand behind his back
                Mascot.set(&t, 1, Mascot.clasped); t.wrist[1] = 0.6; t.curl[1] = 1.5; t.armSwing[0] *= 0.7; t.lean = 0; t.headPitch = 0; t.twist = s * 0.04
            case .zephyr: t.armSwing *= 1.2; t.armOut += SIMD2(repeating: 0.10); t.elbow = SIMD2(repeating: 0.2); t.curl = SIMD2(repeating: 1.7); t.lean = -0.04; t.twist = s * 0.12; t.headPitch = -0.06   // sweeping in, so the cape can follow
            case .kaelen:   // a tired roll of the shoulders, one hand in his pocket
                Mascot.set(&t, 0, Mascot.pocket); t.wrist[0] = 0.3; t.curl[0] = 1.6; t.armSwing[1] *= 0.6; t.lean = 0.02; t.roll = s * 0.022; t.headPitch += 0.03
            case .damian: t.elbow = SIMD2(repeating: 0.20); t.lean = 0.01; t.twist = s * 0.06; t.headPitch = 0   // straight to the point
            case .ponytail: t.elbow = SIMD2(repeating: 0.14); t.lean = 0; t.twist = s * 0.03; t.headPitch = 0; t.armSwing *= 1.1   // marching
            }
            k = 1 - exp(-16 * dt)
        case .dash:
            // Leaning into it, elbows bent, heels kicked up behind her.
            stride += dt * 24
            let s = sin(stride), c = cos(stride), on: Float = seat == 0 ? 1 : 0
            t.yaw = (goal > feet.x ? 1.2 : -1.2) * on
            t.thigh = (SIMD2(-s, s) * 0.72 - 0.12) * on; t.knee = SIMD2(0.25 + 1.15 * max(0, c), 0.25 + 1.15 * max(0, -c)) * on
            t.armSwing = (SIMD2(s, -s) * 0.95 - 0.35) * on; t.elbow = SIMD2(repeating: 1.5 * on); t.curl = SIMD2(repeating: 2.4)
            t.twist = s * 0.10 * on; t.lean = 0.17 * on; t.headPitch = -0.06; e.smile = 0.4
            k = 1 - exp(-18 * dt)
        case .poke:
            guard let a = aim, let now = move else { break }
            let i = a.facing > 0 ? 0 : 1, one = i == 0 ? SIMD2<Float>(1, 0) : SIMD2<Float>(0, 1), other = SIMD2<Float>(1, 1) - one
            t.yaw = now.facing * Poke.yaw; t.lean = 0; t.tilt = 0; e.smile = 0.5
            switch now.stage {
            case .crouch: t.armSwing = SIMD2(repeating: -0.8); t.elbow = SIMD2(repeating: 0.4); t.lean = 0.2
            case .up:   // off one leg, the other knee high, arms thrown up
                t.armSwing = one * 2.3 + other * 1.1; t.elbow = SIMD2(repeating: 0.5); t.thigh = one * -1.15 + other * 0.45; t.knee = one * 1.35 + other * 0.35; t.lean = 0.08; t.headPitch = -0.2
            case .kick:   // both feet against it, knees bent to push off
                t.armSwing = SIMD2(repeating: 0.9); t.elbow = SIMD2(repeating: 0.9); t.thigh = one * -1.35 + other * -0.95; t.knee = one * 1.0 + other * 1.1; t.lean = 0.15
            case .slide:   // down on one hip, a leg out in front, a hand trailing on the floor
                t.thigh = one * -1.45 + other * -1.50; t.knee = one * 2.55 + other * 0.10; t.lean = -0.50; t.headPitch = 0.25
                t.armSwing = one * -0.9 + other * 0.9; t.armOut = SIMD2(repeating: 0.35); t.elbow = SIMD2(repeating: 0.35); e.smile = 0.8
            case .hop:   // one leg and then the other
                let left = Int(time / Poke.hop) % 2 == 0, up = left ? SIMD2<Float>(1, 0) : SIMD2<Float>(0, 1), down = SIMD2<Float>(1, 1) - up
                t.thigh = up * -1.05 + down * 0.20; t.knee = up * 1.25 + down * 0.35; t.armSwing = down * 1.0 - up * 0.7; t.elbow = SIMD2(repeating: 0.9); t.lean = 0.10; e.smile = 0.8
            case .windup:   // up behind her head, weight on the back foot
                t.armSwing = one * 2.75 + other * 1.3; t.elbow = one * 1.5 + other * 0.2; t.lean = -0.20; t.twist = a.facing * 0.2; t.thigh = other * -0.55; t.knee = other * 0.7; t.headPitch = -0.2
            case .throwing:
                let through = smooth(0, 0.14, time - Poke.windup), rest = smooth(0.35, 0.7, time - Poke.windup)
                t.armSwing = one * mix(mix(2.75, 1.0, through), 0.1, rest) - other * 0.5 * (1 - rest); t.elbow = one * 0.1 + other * 0.4; t.lean = 0.22 * (1 - rest); t.twist = -a.facing * 0.2 * (1 - rest)
                t.thigh = (one * 0.35 - other * 0.35) * (1 - rest); t.knee = (one * 0.35 + other * 0.2) * (1 - rest); t.headPitch = -0.25; e.smile = 0.6
            case .dive:   // head first into the portal, arms ahead
                t.armSwing = one * 1.65 + other * 1.35; t.elbow = SIMD2(repeating: 0.15); t.lean = 0.38; t.thigh = one * -0.95 + other * 0.60; t.knee = one * 0.9 + other * 0.5; t.headPitch = -0.2; e.smile = 0.9
            case .flip:   // tucked up small
                t.armSwing = SIMD2(repeating: 1.0); t.elbow = SIMD2(repeating: 1.1); t.thigh = SIMD2(repeating: -1.45); t.knee = SIMD2(repeating: 2.0); t.lean = 0.45; t.headPitch = 0.3
            case .press:
                // The arm nearer to you draws back, then goes out straight behind her index finger.
                let out = smooth(touch - 0.15, touch - 0.05, time)
                t.armSwing = one * (a.aim - 0.75 * (1 - out)) + other * -0.55 * out; t.elbow = one * 1.5 * (1 - out) + other * 0.5; t.armOut = other * 0.25; t.point = one; t.curl = one * 3.6 + other
                if a.jump > 0 { t.thigh = one * 0.15 - other * 0.85; t.knee = one * 0.5 + other * 1.4 }
                t.headPitch = max(-0.35, min(0.3, (.pi / 2 - a.aim) * 0.4))
            }
            k = 1 - exp(-24 * dt)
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
            case .rei: t.knee *= 0.4; t.lean += 0.06; t.headPitch += 0.06
            case .sora: t.knee = .zero; t.lean -= 0.02
            case .zephyr: t.knee = .zero; t.lean -= 0.07; t.headPitch -= 0.06
            case .kaelen: t.knee = .zero; t.lean -= 0.08; t.headRoll -= 0.05
            case .damian: t.knee = .zero; t.lean -= 0.03; t.headPitch -= 0.03
            case .bram: break
            }
        case .leap:
            // Arms back as she crouches, then thrown up. Onto a low edge she only needs them for balance, and tucks her knees.
            let low = (grip?.y ?? 0) - area.minY < 1.3 * height
            t.yaw = side * .pi; t.headPitch = -0.25
            if time < 0.27 { t.armSwing = SIMD2(repeating: -0.75); t.armOut = SIMD2(repeating: 0.12); t.elbow = SIMD2(repeating: 0.2); t.lean = 0.22; t.headPitch = -0.35 }
            else if low { t.armOut = SIMD2(repeating: time < 0.62 ? 1.0 : 0.65); t.armSwing = SIMD2(repeating: 0.45); t.elbow = SIMD2(repeating: 0.75); t.headPitch = 0.05; t.lean = 0.12; if time < 0.62 { t.thigh = SIMD2(-1.0, -0.8); t.knee = SIMD2(1.7, 1.45) } }
            else { t.armOut = SIMD2(repeating: 2.75); t.thigh = SIMD2(-0.55, 0.10); t.knee = SIMD2(1.05, 0.40) }
            k = 1 - exp(-15 * dt)
        case .hang:
            // Seen from behind: she faces the window she is climbing.
            // Her weight swings from her hands, a knee comes up to help her over, and then she leans on straight arms. `clasp` does the arms.
            let p = pull, a = min(1, p), b = max(0, p - 1), free = (1 - a), work = a * (1 - b), s = sin(clock * 2.6)
            t.yaw = side * .pi; t.armOut = SIMD2(repeating: mix(2.75, 0.30, b)); t.curl = SIMD2(repeating: mix(3.2, 0.6, b)); t.lift = SIMD2(repeating: 1.25 * b)
            t.roll = (0.13 * exp(-1.5 * time) * sin(time * 5.5) + 0.018 * s) * free + 0.03 * side * work
            t.tilt = -t.roll * 0.9 - 0.10 * side * work
            t.lean = -0.04 * free + 0.08 * work + 0.20 * b; t.headPitch = -0.30 * free - 0.10 * work + 0.05 * b; t.headRoll = -t.roll
            let up = side > 0 ? SIMD2<Float>(1, 0) : SIMD2<Float>(0, 1), down = SIMD2<Float>(1, 1) - up
            t.thigh = (SIMD2(-0.14 + s * 0.12, -0.14 - s * 0.12) - 0.12 * up) * free + (-1.0 * up + 0.06 * down) * work + SIMD2(repeating: 0.10 * b)
            t.knee = (SIMD2(0.34 - s * 0.14, 0.34 + s * 0.14) + 0.30 * up) * free + (1.45 * up + 0.30 * down) * work + (0.30 * up + 0.55 * down) * b
            k = 1 - exp(-14 * dt)
        case .ledge:
            // Hands on the edge beside her, legs swinging in turn.
            let pace: Float = switch nature { case .original: 1.7; case .buns: 2.0; case .blazer: 1.9; case .mira: 1.6; case .ponytail: 2.2; case .pip: 3.0; case .bob: 4.2; case .rei: 1.8; case .sora: 1.5; case .zephyr: 1.9; case .kaelen: 1.4; case .damian: 1.5; case .bram: 2 }
            let on = smooth(0.9, 1, seat), far: Float = nature == .bob ? 0.55 : [.ponytail, .mira, .sora, .kaelen, .damian].contains(nature) ? 0.30 : 0.45, s = sin(clock * pace)
            t.yaw = side * 0.72; t.headYaw -= side * 0.40
            t.knee = SIMD2(-far * 0.75 + s * far, -far * 0.75 - s * far) * on
            t.armOut = SIMD2(repeating: 0.24); t.armSwing = SIMD2(repeating: -0.12); t.elbow = SIMD2(repeating: 0.10); t.elbowOut = SIMD2(repeating: -0.08)
            t.lean = -0.04 + breath * 0.008; t.roll = s * 0.012; t.headRoll += sin(clock * pace * 0.5) * 0.05; e.smile = max(e.smile, 0.4)
            if nature == .mira { t.headPitch -= 0.06 }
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
            case .bram: break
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
            case .rei:
                // Rubs the back of his neck and looks anywhere but at you.
                if let a = Habit.arms["nape"]?[0] { Mascot.set(&t, 0, a.lowHalf); t.palm[0] = a[4]; t.lift[0] = a[5]; t.wrist[0] = a[6] + sin(time * 5) * 0.08; t.curl[0] = a[7] }
                Mascot.set(&t, 1, Mascot.pocket); t.wrist[1] = 0.3; t.curl[1] = 1.6
                t.headYaw = 0.30; t.headPitch = 0.12; t.headRoll = 0.08; e.gaze = SIMD2(0.75, -0.25)
            case .sora:
                // Pushes his glasses up with one finger. A pause, and the smallest smile.
                let up = smooth(0.2, 0.9, time) * (1 - smooth(2.4, 3.1, time)), push = smooth(1.0, 1.3, time) * (1 - smooth(1.7, 2.1, time))
                if let a = Habit.arms["bridge"]?[0] {
                    let rest = SIMD4(t.armSwing[0], t.armOut[0], t.elbow[0], t.elbowOut[0])
                    Mascot.set(&t, 0, simd_mix(rest, a.lowHalf, SIMD4(repeating: up))); t.palm[0] = a[4] * up; t.lift[0] = (a[5] + 0.05 * push) * up; t.wrist[0] = a[6] * up; t.curl[0] = mix(1, a[7], up); t.point[0] = up
                }
                Mascot.set(&t, 1, Mascot.clasped); t.wrist[1] = 0.6; t.curl[1] = 1.5
                t.headPitch = 0.07 * up - 0.05 * push; t.headYaw *= 1 - up; t.lean = -0.02; e.lid = push > 0.3 ? 1 : 0; e.smile = 0.5
            case .zephyr:
                // A fist to his chest, then one arm flung wide at a crowd only he can see.
                let fling = smooth(1.5, 1.95, time), home = smooth(4.0, 4.7, time)
                let chest: SIMD4<Float> = [0.80, 0.02, 1.30, -1.45], wide: SIMD4<Float> = [0.35, 1.35, 0.15, 0.10], rest = SIMD4(t.armSwing[0], t.armOut[0], t.elbow[0], t.elbowOut[0])
                Mascot.set(&t, 0, simd_mix(simd_mix(chest, wide, SIMD4(repeating: fling)), rest, SIMD4(repeating: home)))
                Mascot.set(&t, 1, Mascot.akimbo); t.wrist[1] = 0.35; t.curl = SIMD2(mix(3.2, 0.3, fling), 1.8)
                t.lean = -0.05 - 0.05 * fling * (1 - home); t.headPitch = 0.10 * (1 - fling) - 0.12 * fling * (1 - home); t.headYaw = -0.25 * fling * (1 - home); t.twist = -0.08 * fling * (1 - home)
                e.lid = time < 1.4 ? 1 : 0; e.smile = 0.6; e.mouth = fling > 0.5 && time < 3.2 ? 0.4 : 0; k = 1 - exp(-13 * dt)
            case .kaelen:
                // Tugs his coat straight, then shakes his head at the state of things.
                let tug = smooth(0.2, 0.8, time) * (1 - smooth(2.2, 2.9, time)), pull = smooth(1.0, 1.2, time) * (1 - smooth(1.4, 1.7, time)), after = smooth(2.8, 3.3, time) * (1 - smooth(4.4, 4.9, time))
                for i in 0..<2 { if let a = Habit.arms["fiddle"]?[i] {
                    let rest = SIMD4(t.armSwing[i], t.armOut[i], t.elbow[i], t.elbowOut[i])
                    Mascot.set(&t, i, simd_mix(rest, a.lowHalf, SIMD4(repeating: tug))); t.elbow[i] -= 0.10 * pull; t.palm[i] = a[4] * tug; t.lift[i] = a[5] * tug; t.wrist[i] = a[6] * tug; t.curl[i] = mix(t.curl[i], a[7], tug)
                } }
                t.headPitch = -0.05 * tug + 0.12 * after; t.headYaw = sin((time - 2.8) * 5.5) * 0.24 * after; t.headRoll = -0.04; e.lid = after > 0.5 ? 0.7 : 0
            case .damian:
                // Straightens his tie, then looks at his watch. You have a minute.
                let tie = smooth(0.1, 0.6, time) * (1 - smooth(1.9, 2.4, time)), look = smooth(2.2, 2.7, time) * (1 - smooth(4.3, 4.9, time))
                for i in 0..<2 {
                    let rest = SIMD4(t.armSwing[i], t.armOut[i], t.elbow[i], t.elbowOut[i])
                    if tie > 0, let a = Habit.arms["fiddle"]?[i] {
                        Mascot.set(&t, i, simd_mix(rest, a.lowHalf, SIMD4(repeating: tie))); t.elbow[i] += 0.05 * sin(time * 7) * tie
                        t.palm[i] = a[4] * tie; t.lift[i] = a[5] * tie; t.wrist[i] = a[6] * tie; t.curl[i] = mix(t.curl[i], a[7], tie)
                    }
                    if i == 1, look > 0 { Mascot.set(&t, 1, simd_mix(SIMD4(t.armSwing[1], t.armOut[1], t.elbow[1], t.elbowOut[1]), [0.392, 0.384, 1.042, -1.727], SIMD4(repeating: look))); t.palm[1] = mix(t.palm[1], -2.1, look); t.curl[1] = mix(t.curl[1], 2.2, look) }
                }
                t.headPitch = -0.05 * tie + 0.26 * look; t.headYaw *= 1 - max(tie, look); t.headYaw += 0.12 * look; t.lean = -0.03
                if look > 0.4 { e.gaze = SIMD2(0.25, -1) }
            case .ponytail:
                // Arms crossed, tapping one foot.
                Mascot.set(&t, 0, [0.492, 0.051, 0.437, -1.402]); Mascot.set(&t, 1, [0.347, 0.046, 0.395, -1.385])
                t.curl = SIMD2(repeating: 1.4); t.headPitch -= 0.05; t.lean = -0.03; t.tilt = 0.03; t.thigh = .zero; t.knee = SIMD2(0, 0.10 * max(0, sin(time * 9)))
            }
        case .habit:
            if habit.seated { restHands(&t); t.lean = 0.02 + breath * 0.008 }
            habit.shape(&t, &e, time: time, clock: clock, peek: smooth(0, 1, peek))
            if habit.seated { t.yaw = side * 0.5; t.headYaw -= side * 0.18 }
            if habit == .popcorn { t.headYaw += side * 0.30 }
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
        if listening && [.idle, .sit, .chair, .habit].contains(mode) && habit != .listen { t.headPitch += 0.035 * sin(clock * 2 * .pi * 1.5) }   // nodding along
        phonesOn = max(0, min(1, phonesOn + (listening || (mode == .habit && habit == .listen) ? 3 : -4) * dt))
        joining = max(0, min(1, joining + (mode == .routine ? dt / 0.5 : -dt / 0.4)))
        if joining == 0 && mode != .routine { routine = nil }

        feel(dt)
        if happy > 0 {
            t.headRoll = sin(clock * 5) * 0.12; t.headPitch = 0.1; if !seated { t.armOut = SIMD2(repeating: 0.06) }
            e.happy = true; e.smile = 1
        }
        react(&e, dt)
        pose.ease(to: t, k)
        fold(dt); dangle(dt)
        let yaw = pose.yaw + spin
        trail.toss = mode == .own && nature == .mira ? smooth(1.2, 1.4, time) * (1 - smooth(1.65, 1.95, time)) : 0
        trail.follow(stage.body, at: V3(Float(feet.x) / h, Float(feet.y) / h, 0), clock: clock, dt: dt)

        frameTime = dt; apply(yaw)
        if e != face { face = e; stage.body.show(e) }
    }

    // MARK: Shared by every body

    private func feel(_ dt: Float) {
        crouch *= exp(-5 * dt)
        happy = max(0, happy - dt); surprise = max(0, surprise - dt); talk = max(0, talk - dt)
    }
    /// Blinking, surprise and talking, over whatever the face was doing.
    private func react(_ e: inout Expression, _ dt: Float) {
        blink -= dt
        if blink < -0.12 { blink = .random(in: 1.8...5) }
        if blink < 0 && surprise <= 0 { e.lid = 1 }
        if surprise > 0 || mode == .held || mode == .fall { e.wide = 1; e.mouth = max(e.mouth, 0.35) }
        if talk > 0 && mode != .stretch && mode != .yawn { e.mouth = sin(clock * 17) > 0 ? 0.55 : 0.1 }
    }
    /// Sitting down and getting up.
    private func fold(_ dt: Float) {
        let hurry: Float = mode == .held || mode == .fall ? 3.5 : mode == .dash || mode == .poke ? 6 : 1.15
        // Floor or chair is settled while she stands, so changing from one to the other means getting up first.
        if seat == 0 { perch = seated && onChair ? 1 : 0 }
        let settled = seated && perch == (onChair ? 1 : 0), wanted = perch == 1 && (settled || seat > 0.02) && mode != .held && mode != .fall && mode != .ledge && mode != .poke
        chairIn = max(0, min(1, chairIn + (wanted ? 2.6 : mode == .held || mode == .fall ? -9 : -3.5) * dt))
        let down = settled && (perch == 0 || chairIn > 0.95 || mode == .ledge)
        seat = max(0, min(1, seat + (down ? 1.15 : -hurry) * dt))
    }
    private func dangle(_ dt: Float) {
        // Swinging from the pointer, like a pendulum hung at the head.
        let vx = dt > 0 ? Float(feet.x - lastFeet.x) / Float(height) / dt : 0
        let pull = mode == .held ? max(-0.42, min(0.42, -vx * 0.12)) : 0
        swingSpeed += ((pull - swing) * 70 - swingSpeed * 7) * dt
        swing += swingSpeed * dt
        lastFeet = feet
    }
    private func shade() {
        stage.shadow.opacity = CGFloat(max(0, 1 - Float(feet.y - area.minY) / Float(height) * 1.4))
    }
    /// Tell a companion what is going on. Everything about how it looks is up to its own body.
    private func move(_ c: Creature, _ dt: Float) {
        let h = Float(height), speed = dt > 0 ? SIMD2(Float(feet.x - lastFeet.x), Float(feet.y - lastFeet.y)) / h / dt : .zero
        if mode == .walk { stride += dt * c.gait.steps } else if mode == .dash { stride += dt * 26 }
        feel(dt); fold(dt); dangle(dt)
        routine = nil; joining = 0; phonesOn = 0
        var e = Expression(), m = Moment()
        m.mode = mode; m.habit = habit; m.time = time; m.clock = clock; m.dt = dt; m.seat = smooth(0, 1, seat); m.raised = perch > 0.5 && mode != .ledge
        m.look = SIMD2(Float(pointer.x - feet.x) / h, Float(pointer.y - feet.y) / h - Float(brow - sunk))
        m.stride = stride; m.heading = mode == .poke ? move?.facing ?? 1 : goal > feet.x ? 1 : -1; m.aim = aim?.aim ?? 0; m.touch = touch; m.stage = move?.stage ?? .press; m.flip = flip; m.side = side; m.pull = mode == .hang ? pull : 0; m.crouch = crouch; m.spin = spin; m.swing = swing; m.speed = speed; m.happy = happy > 0; m.listening = listening
        c.act(m, &e); react(&e, dt)
        if happy > 0 || e.happy { e.lid = 0 }
        stage.props.dial = countdown.map { Float($0.left(now()) / $0.length) }; stage.props.now = now()
        stage.props.clock(mode == .habit && habit == .clock, at: c.clockAt, turn: c.whole.simdWorldOrientation, size: c.size * 1.35, dt: dt)
        stage.shadow.simdPosition = V3(0, -Float(feet.y - area.minY) / Float(height) - 0.036, -0.6); shade()
        if e != face { face = e; c.show(e) }
    }

    private let euler = SCNNode()
    private var frameTime: Float = 0
    private var lastGrip: (id: Int, x: CGFloat, y: CGFloat)?, lastUp: Float = 0   // while her hands let go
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
        // Off the ground it is her hands or her seat that hold her, so moving her legs must not move the rest.
        if mode == .hang || mode == .ledge || (mode == .leap && time > 0.35) || (mode == .poke && feet.y > area.minY) { lift = (0.14 * cos(1.5) + 0.15 - 0.29) * sit }
        // On a chair her thighs lie level from the hip itself, which is higher and further forward than where her legs hang under the skirt.
        let onSeat = sit * perch, forward = V3(0, 0.097, 0.108) * onSeat
        lift -= forward.y
        for i in 0..<2 { b.thigh[i].simdPosition = b.hipsAt[i] + forward }
        let q = simd_quatf(angle: swing + pose.roll, axis: V3(0, 0, 1)) * simd_quatf(angle: yaw, axis: V3(0, 1, 0))
        let hang = V3(0, 0.85, 0), swingOnly = simd_quatf(angle: swing, axis: V3(0, 0, 1))
        b.root.simdOrientation = q
        b.root.simdPosition = hang - swingOnly.act(hang) + V3(0, lift, 0) + q.act(V3(0, 0, -Chair.back * onSeat))
        let over = simd_quatf(angle: flip, axis: V3(1, 0, 0)), middle = V3(0, 0.50, 0)   // a flip goes round her middle
        if flip != 0 { b.root.simdOrientation = q * over; b.root.simdPosition += q.act(middle - over.act(middle)) }
        if mode == .hang { let from = V3(0, 0.95, 0); b.root.simdPosition += from - simd_quatf(angle: pose.roll, axis: V3(0, 0, 1)).act(from) }   // her hands are what she swings from
        let tilt = pose.tilt * (1 - sit)
        func turned(_ x: Float, _ y: Float, _ z: Float) -> simd_quatf { euler.simdEulerAngles = V3(x, y, z); return euler.simdOrientation }
        var s = Stance()
        s.place = b.root.simdPosition; s.turn = b.root.simdOrientation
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
            s.limbs[10 + i] = turned(([.held, .hang].contains(mode) && sit == 0 ? 0.35 : -(thigh[i] + knee[i]) * mix(0.85, 0.5, perch * sit)) * (1 - tuck) + 1.38 * tuck, 0, -inward)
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
        let firm: Float = mode == .hang ? 1 : mode == .leap && time > 0.35 && (grip?.y ?? 0) - area.minY >= 1.3 * height ? 1 : 0
        hold = mode == .held || mode == .fall ? max(0, hold - frameTime * 9) : max(0, min(1, hold + (firm > 0 ? 4.5 : -4) * frameTime))
        if hold > 0, let g = grip ?? lastGrip {
            lastGrip = g
            b.clasp(&s, edge: Float((g.y - feet.y) / height) / b.size, up: mode == .hang ? max(0, pull - 1) : mode == .leap ? 0 : lastUp, facing: simd_quatf(angle: yaw, axis: V3(0, 1, 0)), smooth(0, 1, hold))
            if mode == .hang { lastUp = max(0, pull - 1) }
        }
        b.hold(s, grounded: mode != .held && mode != .fall && !aloft && !(mode == .poke && feet.y > area.minY) && sit * floor < 0.3)
        b.setFingers(s.fingers)
        b.root.simdPosition *= b.size
        b.setSkirt(skirt, lap: sit * floor, chair: onSeat)
        stage.chair.place(here: chairIn, sit: sit, yaw: side * 0.5, size: b.size)
        stage.props.dial = countdown.map { Float($0.left(now()) / $0.length) }; stage.props.now = now()
        stage.props.place(mode == .habit ? habit : nil, body: b, time: time, clock: clock, yaw: habit.seated ? side * 0.5 : yaw, dt: frameTime)
        b.phones.isHidden = phonesOn <= 0; b.phones.simdScale = V3(1 + 0.35 * (1 - phonesOn), 1, 1)   // pulled apart to go on
        b.setHair(trail.locks); b.setTie(trail.tie)
        stage.shadow.simdPosition = V3(joining > 0 ? b.root.simdPosition.x * joining : 0, -Float(feet.y - area.minY) / Float(height) - 0.036, -0.6)
        shade()
    }
}
