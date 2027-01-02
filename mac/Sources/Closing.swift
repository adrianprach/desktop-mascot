import Foundation

extension Pane {
    /// The corner where a window keeps its close and minimise buttons, whichever size its title bar is.
    var buttons: CGRect { CGRect(x: frame.minX, y: frame.maxY - 44, width: 84, height: 44) }
    /// The window whose buttons the pointer is close to, on or beside it.
    static func near(_ p: CGPoint, _ panes: [Pane]) -> Pane? {
        func close(_ w: Pane) -> Bool { w.frame.width >= 160 && CGRect(x: w.frame.minX - 50, y: w.frame.maxY - 60, width: 145, height: 100).contains(p) }
        return panes.first { $0.frame.contains(p) || close($0) }.flatMap { close($0) ? $0 : nil }
    }
    /// Where on the buttons she aims while you are still on your way there.
    func likely(_ p: CGPoint) -> CGPoint { CGPoint(x: min(max(p.x, frame.minX + 16), frame.minX + 40), y: min(max(p.y, frame.maxY - 26), frame.maxY - 14)) }
    /// The second button along, for a click among them. Title bars differ, so between the two this is a good guess.
    func minimises(_ p: CGPoint) -> Bool { p.x - frame.minX > 30 }
    /// The window whose buttons are at a point. Only the one in front counts there.
    static func pressed(_ p: CGPoint, _ panes: [Pane]) -> Pane? {
        guard let top = panes.first(where: { $0.frame.contains(p) }), top.frame.width >= 160, top.buttons.contains(p) else { return nil }
        return top
    }
}

/// How she gets a fingertip to a button, parkour style. A low one she presses standing. For a higher one she leaps off her run and flips on the way,
/// and for a really high one she runs past below it, kicks off halfway up as if there were a wall, and flips back to it.
struct Poke {
    /// `facing` and `aim` are for the press itself (0 points down, half a turn is up). `x` and `jump` are where her feet are then, `launch` is where she leaves the floor.
    /// Ways to do it. A flip does for any button; the others need room, and say so.
    enum Trick: CaseIterable { case flip, slide, stairs, ball, windows, portal }
    let trick: Trick
    /// The steps she hops up, the last one under the button. And where the ball left her hand.
    private(set) var steps: [CGPoint] = [], thrown: CGPoint?
    /// Her way over the windows, from edge to edge. The last leg ends at the button.
    private(set) var legs: [(from: CGPoint, to: CGPoint, start: Float, long: Float)] = []
    /// Where the portal she goes in by stands, on which side of her, and the one she comes out of.
    private(set) var gateIn = CGPoint.zero, gateOut = CGPoint.zero, into: CGFloat = 1
    private var begin = CGPoint.zero, ground: CGFloat = 0
    var minimise = false
    /// She set off because the pointer came close. The window is still there.
    var early = false
    var spot: CGPoint, facing: Float, aim: Float, x: CGFloat, jump: CGFloat, launch: CGFloat, wall: CGPoint?
    private let height: CGFloat, floor: CGFloat
    static let windup: Float = 0.20, gliding: Float = 0.34, hop: Float = 0.14, through: Float = 0.26, landing: Float = 0.05
    static let yaw: Float = 1.2, wind: Float = 0.07, kick: Float = 0.05

    /// `now` is where she is, `ground` the window edge she is on if it is not the floor, and `tops` the edges she may use. Lengths of her arm are in body heights, and `most` is how high it points before it would cover her face.
    init?(_ trick: Trick, _ spot: CGPoint, from now: CGPoint, on ground: CGFloat? = nil, over tops: [Ledge] = [], arm: (shoulder: Float, out: Float, long: Float, most: Float), height h: CGFloat, area: CGRect) {
        self.trick = trick; self.spot = spot; height = h; floor = area.minY; begin = now; self.ground = ground ?? area.minY
        let feet = now.x
        let up = Float((spot.y - area.minY) / h), room = (area.minX + 0.2 * h)...(area.maxX - 0.2 * h)
        func kept(_ v: CGFloat) -> CGFloat { min(max(v, room.lowerBound), room.upperBound) }
        aim = acos(max(cos(arm.most), min(0.95, (arm.shoulder - up) / arm.long)))
        jump = max(0, CGFloat(up - arm.shoulder + arm.long * cos(arm.most))) * h
        if trick == .ball {
            // From where she is if that is a fair distance, or from two heights away, on whichever side has room.
            let side: CGFloat = feet < spot.x ? -1 : 1, off = abs(feet - spot.x)
            let stand = (0.9 * h...3 * h).contains(off) ? feet : [spot.x + side * 2 * h, spot.x - side * 2 * h].first(where: room.contains) ?? feet
            guard abs(stand - spot.x) >= 0.7 * h else { return nil }
            jump = 0; x = stand; launch = stand; facing = stand < spot.x ? 1 : -1
            return
        }
        let away = CGFloat(arm.long * sin(aim) * sin(Poke.yaw) - arm.out * cos(Poke.yaw)) * h
        let gate = 0.8 * h, behind = trick == .portal ? gate : 0   // room to come out of a portal
        let way: CGFloat = feet < spot.x ? 1 : -1, past = spot.x + way * away
        if trick == .flip && jump > 1.1 * h && room.contains(past + way * 0.6 * h) {
            facing = Float(-way); x = past; launch = kept(past - way * 0.35 * h)
            wall = CGPoint(x: past + way * 0.6 * h, y: area.minY + jump * 0.5)
            return
        }
        // From the side she is on, unless the edge of the screen is in the way.
        facing = Float(way)
        if !room.contains(spot.x - way * (away + behind)) { facing = -facing }
        x = spot.x - CGFloat(facing) * away
        // Right in the corner of the screen she cannot stand that close, so she reaches further out and jumps to suit.
        if !room.contains(x) {
            x = kept(x); facing = x < spot.x ? 1 : -1
            aim = .pi - asin(min(1, (Float(abs(spot.x - x) / h) + arm.out * cos(Poke.yaw)) / (arm.long * sin(Poke.yaw))))
            jump = max(0, CGFloat(up - arm.shoulder + arm.long * cos(aim))) * h
        }
        // A run-up, or from where she is if that is nearer.
        launch = x
        switch trick {
        case .slide:
            launch = x - CGFloat(facing) * 1.3 * h
            guard room.contains(launch), jump < 1.1 * h else { return nil }
        case .stairs:
            let n = Int((jump / (0.5 * h)).rounded(.up)); launch = x - CGFloat(facing) * CGFloat(n) * 0.42 * h
            guard n >= 2, room.contains(launch) else { return nil }
            for i in 1...n { steps.append(CGPoint(x: launch + (x - launch) * CGFloat(i) / CGFloat(n), y: area.minY + jump * CGFloat(i) / CGFloat(n))) }
        case .windows:
            let end = CGPoint(x: x, y: area.minY + jump)
            guard ground != nil || jump > 0.45 * h, let stops = Poke.route(from: now, aloft: ground != nil, to: end, tops, h) else { return nil }
            var from = now
            if ground == nil, let one = stops.first { let run = one.x + (feet < one.x ? -0.7 : 0.7) * h; from.x = abs(feet - one.x) < 0.7 * h ? feet : kept(run); launch = from.x }
            var t = Poke.wind
            for p in stops + [end] { let long = 0.19 + 0.045 * Float(hypot(p.x - from.x, p.y - from.y) / h); legs.append((from, p, t, long)); t += long + Poke.landing; from = p }
        case .portal:
            into = way; if !room.contains(feet + into * gate) { into = -into }
            guard hypot(spot.x - feet, spot.y - now.y) > 1.5 * h, room.contains(feet + into * gate), room.contains(x - CGFloat(facing) * gate) else { return nil }
            launch = feet
            gateIn = CGPoint(x: feet + into * gate / 2, y: self.ground + 0.5 * h); gateOut = CGPoint(x: x - CGFloat(facing) * gate / 2, y: area.minY + jump - dip / 2 + 0.5 * h)
        default: break
        }
        if trick == .flip && jump > 0 { let back = kept(x - CGFloat(facing) * min(0.8 * h, jump)); launch = (feet - x) * (back - x) > 0 && abs(feet - x) < abs(back - x) ? feet : back }
    }
    /// The windows to touch on the way: as many as lead there, three at most. Straight there is fine only from up on a window.
    static func route(from start: CGPoint, aloft: Bool, to end: CGPoint, _ tops: [Ledge], _ h: CGFloat) -> [CGPoint]? {
        func far(_ a: CGPoint, _ b: CGPoint) -> CGFloat { hypot(a.x - b.x, a.y - b.y) }
        /// How far she can jump. A run along the floor takes her below the first one.
        func can(_ a: CGPoint, _ b: CGPoint, running: Bool) -> Bool { b.y - a.y < 1.7 * h && a.y - b.y < 2.2 * h && (running || abs(a.x - b.x) < 3 * h) }
        var best: [CGPoint]?, short = CGFloat.infinity
        func look(_ path: [CGPoint], _ used: Set<Int>, _ long: CGFloat) {
            let at = path.last ?? start, floor = path.isEmpty && !aloft
            if !floor, can(at, end, running: false) {
                let all = long + far(at, end)
                if path.count > (best?.count ?? -1) || (path.count == best!.count && all < short) { best = path; short = all }
            }
            guard path.count < 3 else { return }
            for l in tops.prefix(8) where !used.contains(l.id) {
                for s in l.spans {
                    func near(_ v: CGFloat) -> CGFloat { min(max(v, s.lowerBound), s.upperBound) }
                    for x in Set([s.lowerBound, s.upperBound, (s.lowerBound + s.upperBound) / 2, near(at.x), near(end.x)]) {
                        let p = CGPoint(x: x, y: l.y), hop = far(at, p)
                        // Always on towards the button, and never a mere shuffle.
                        if can(at, p, running: floor), hop > 0.6 * h, far(p, end) > 0.4 * h, far(p, end) < far(at, end) - 0.2 * h { look(path + [p], used.union([l.id]), long + hop) }
                    }
                }
            }
        }
        look([], [], 0)
        return best
    }
    /// How far below the button's height she comes out of the portal.
    private var dip: CGFloat { min(0.12 * height, jump) }
    /// Seconds to the wall, and from there or the floor to the button.
    private var first: Float { wall.map { 0.17 + 0.05 * min(4, Float(($0.y - floor) / height)) } ?? 0 }
    private var second: Float { let from = wall.map { $0.y - floor } ?? 0; return 0.27 + 0.06 * min(4, Float((jump - from) / height)) }
    /// When her finger gets there.
    var touch: Float {
        switch trick {
        case .flip: break
        case .slide: return Poke.gliding + (jump > 0 ? 0.22 + 0.07 * Float(jump / height) : 0.20)
        case .stairs: return Float(steps.count) * Poke.hop + 0.18
        case .windows: return legs.last!.start + legs.last!.long
        case .portal: return Poke.through + 0.25
        case .ball: return Poke.windup + flight
        }
        return jump <= 0 ? 0.25 : Poke.wind + (wall == nil ? 0 : first + Poke.kick) + second
    }
    private var flight: Float { 0.22 + 0.035 * Float(hypot(spot.x - x, spot.y - floor) / height) }
    /// Seconds from the touch until she is done.
    var after: Float { trick == .ball ? 0.7 : jump > 0 ? 0.25 : 0.8 }
    enum Stage { case press, crouch, up, kick, flip, slide, hop, windup, throwing, dive }

    /// How far each step has popped up: just before she needs it.
    func stairs(_ t: Float) -> [(at: CGPoint, out: CGFloat)] { steps.enumerated().map { i, p in (p, CGFloat(smooth(0, 0.13, t - (Float(i) - 0.35) * Poke.hop) * (1 - smooth(after - 0.12, after, t - touch)))) } }
    /// Both portals and how far each has opened: one beside her, one by the button.
    func portals(_ t: Float) -> [(at: CGPoint, out: CGFloat)] {
        guard trick == .portal else { return [] }
        return [(gateIn, CGFloat(smooth(0, 0.09, t) * (1 - smooth(Poke.through, Poke.through + 0.16, t)))), (gateOut, CGFloat(smooth(Poke.through - 0.12, Poke.through, t) * (1 - smooth(touch + 0.02, touch + 0.2, t))))]
    }
    /// Halfway through a portal only one side of her shows: the part of the desktop to the right of `x`, or to its left if `side` is negative.
    func cut(_ t: Float) -> (x: CGFloat, side: CGFloat)? {
        guard trick == .portal, t < touch else { return nil }
        return t < Poke.through ? (gateIn.x, -into) : (gateOut.x, CGFloat(facing))
    }
    /// The ball: in her hand, on its way in an arc, and then bouncing off.
    mutating func ball(_ t: Float, hand: CGPoint) -> (at: CGPoint, turn: CGFloat, seen: CGFloat)? {
        guard trick == .ball else { return nil }
        if t < Poke.windup { return (hand, 0, 1) }
        let from = thrown ?? hand; thrown = from
        let k = CGFloat((t - Poke.windup) / flight), turn = -CGFloat(facing) * k * 7
        if k < 1 { return (CGPoint(x: from.x + (spot.x - from.x) * k, y: from.y + (spot.y - from.y) * k + 0.35 * height * 4 * k * (1 - k)), turn, 1) }
        let s = CGFloat(t - touch)
        return (CGPoint(x: spot.x - CGFloat(facing) * 0.9 * height * s, y: spot.y + (0.8 * s - 3.5 * s * s) * height), turn, CGFloat(1 - smooth(0.4, 0.65, Float(s))))
    }

    /// Where she is at a time, which way she faces and how far round her flip has got.
    func at(_ t: Float) -> (feet: CGPoint, facing: Float, flip: Float, stage: Stage) {
        switch trick {
        case .flip: break
        case .ball: return (CGPoint(x: x, y: floor), facing, 0, t < Poke.windup ? .windup : .throwing)
        case .windows:
            for (i, l) in legs.enumerated() where t < l.start + l.long {
                let last = i == legs.count - 1, way: Float = last || abs(l.to.x - l.from.x) < 1 ? facing : l.to.x > l.from.x ? 1 : -1
                if t < l.start { return (l.from, way, 0, i == 0 ? .crouch : .kick) }
                let k = CGFloat((t - l.start) / l.long), up = l.to.y - l.from.y, rising = last && up > 0
                let y = l.from.y + (rising ? up * sin(k * .pi / 2) : up * k + (0.20 * height + max(0, up) * 0.15) * 4 * k * (1 - k))
                let done = (l.long - 0.12) / l.long, round = last ? 2 * Float.pi * smooth(0.04, done, Float(k)) : 0
                return (CGPoint(x: l.from.x + (l.to.x - l.from.x) * k, y: y), way, round, !last ? .up : Float(k) < done ? .flip : .press)
            }
            return (legs.last!.to, facing, 0, .press)
        case .portal:
            if t < Poke.through {
                let k = CGFloat(max(0, (t - 0.06) / (Poke.through - 0.06)))
                return (CGPoint(x: begin.x + into * 0.8 * height * k, y: begin.y + (ground - begin.y) * CGFloat(smooth(0, 0.12, t))), Float(into), 0, t < 0.06 ? .crouch : .dive)
            }
            let k = CGFloat(min(1, (t - Poke.through) / (touch - Poke.through))), out = 1 - (1 - k) * (1 - k)
            return (CGPoint(x: x - CGFloat(facing) * 0.8 * height * (1 - out), y: floor + jump - dip * (1 - out)), facing, 0, .press)
        case .slide:
            let k = min(1, t / Poke.gliding), slid = CGFloat(1 - (1 - k) * (1 - k))
            if k < 1 { return (CGPoint(x: launch + (x - launch) * slid, y: floor), facing, 0, k < 0.85 ? .slide : .press) }
            return (CGPoint(x: x, y: floor + jump * CGFloat(sin(min(1, (t - Poke.gliding) / (touch - Poke.gliding)) * .pi / 2))), facing, 0, .press)
        case .stairs:
            let n = Int(t / Poke.hop)
            guard n < steps.count else { return (steps.last!, facing, 0, .press) }
            let from = n == 0 ? CGPoint(x: launch, y: floor) : steps[n - 1], to = steps[n], k = CGFloat(t / Poke.hop) - CGFloat(n)
            return (CGPoint(x: from.x + (to.x - from.x) * k, y: from.y + (to.y - from.y) * k + 0.13 * height * 4 * k * (1 - k)), facing, 0, .hop)
        }
        guard jump > 0 else { return (CGPoint(x: x, y: floor), facing, 0, .press) }
        let start = CGPoint(x: launch, y: floor), end = CGPoint(x: x, y: floor + jump), way: Float = wall == nil ? facing : -facing
        func along(_ a: CGPoint, _ b: CGPoint, _ k: Float) -> CGPoint { CGPoint(x: a.x + (b.x - a.x) * CGFloat(k), y: a.y + (b.y - a.y) * CGFloat(sin(k * .pi / 2))) }
        if t < Poke.wind { return (start, way, 0, .crouch) }
        var from = start, since = t - Poke.wind
        if let wall {
            if since < first { return (along(start, wall, since / first), way, 0, .up) }
            if since < first + Poke.kick { return (wall, way, 0, .kick) }
            from = wall; since -= first + Poke.kick
        }
        let k = min(1, since / second), done = (second - 0.15) / second
        // Little jumps have no time for a flip.
        let round = jump > 0.45 * height ? 2 * Float.pi * smooth(0.06, done, k) : 0
        return (along(from, end, k), facing, round, k < done && round > 0 ? .flip : .press)
    }
}

extension Mascot {
    /// You closed or minimised a window with its button. She runs over and presses it as well, unless she is in the middle of something.
    /// `early` is when your pointer only comes close to it. The click then finds her on her way, or done already.
    func shut(at spot: CGPoint, minimise: Bool = false, early: Bool = false) {
        func same(_ p: CGPoint) -> Bool { hypot(p.x - spot.x, p.y - spot.y) < 60 }
        if !early {
            if let e = eager, same(e.spot), now().timeIntervalSince(e.at) < 5 { eager = nil; return }
            if let a = aim, a.early, same(a.spot) { sure(at: spot, minimise: minimise); return }
        }
        guard sight != nil, !posing, !hushed, !focusing, area.contains(spot) else { return }
        guard ![.held, .fall, .routine, .sulk, .sleep, .dash, .poke].contains(mode) else { return }
        // From a window she can go straight on over the others or through a portal.
        if mode == .ledge && spring(to: spot, minimise: minimise, early: early) { return }
        if aloft { comeDown { [unowned self] in shut(at: spot, minimise: minimise, early: early) } } else { dash(to: spot, minimise: minimise, early: early) }
    }
}

extension Look {
    /// Said now and then as she presses it.
    var shutting: [String] {
        switch self {
        case .original: ["...Closed."]
        case .blazer: ["Got it for you."]
        case .buns: ["Mm. Bye, window."]
        case .bob: ["Boop! I helped!"]
        case .ponytail: ["One less distraction."]
        case .pip: ["Target eliminated."]
        case .mira: ["You're welcome."]
        case .rei: ["Handled."]
        case .sora: ["Allow me."]
        case .zephyr: ["Begone!"]
        case .kaelen: ["Case closed."]
        case .damian: ["Done. Next."]
        case .bram: ["Boop. All gone."]
        }
    }
}
