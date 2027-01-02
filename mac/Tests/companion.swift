import AppKit
import SceneKit
import simd

/// Bram has his own body, so he has his own checks. Deciding what to do is shared with everyone; here it is seen on him.
func testCompanion() {
    let who = f.stage.companion as! Bram, beside = { mouse = CGPoint(x: m.feet.x + 300, y: m.feet.y + 60) }
    func paws() -> [V3] { ["pawL", "pawR"].map { who.joints[$0]!.simdWorldPosition } }
    func level(_ joint: String) -> Float { who.joints[joint]!.simdWorldPosition.y }
    func sound() -> Bool { who.joints.values.allSatisfy { let p = $0.simdWorldPosition; return p.x.isFinite && p.y.isFinite && p.z.isFinite && simd_length(p) < 3 } }
    func until(_ mode: Mode, _ most: Int = 400) { for _ in 0..<most where m.mode != mode { run(0.05) } }
    let stump = who.held["stump"]!.node

    // Being there.
    m.place(CGPoint(x: -29300, y: -29600), falling: true); run(0.15); need(m.mode == .fall, "drops in from above"); snap("fall")
    run(1.2); need(m.mode == .idle && m.feet.y == floor.minY, "lands on the floor")
    mouse = CGPoint(x: m.feet.x + 500, y: m.feet.y + 500); run(1); let right = who.joints["head"]!.simdWorldOrientation.act(V3(0, 0, 1)).x; snap("look right")
    mouse = CGPoint(x: m.feet.x - 500, y: m.feet.y + 100); run(1); let left = who.joints["head"]!.simdWorldOrientation.act(V3(0, 0, 1)).x
    need(right > 0.25 && left < -0.25, "looks where the pointer goes")
    need(f.panel.ignoresMouseEvents, "clicks beside him pass through"); mouse = CGPoint(x: m.feet.x, y: m.feet.y + 100); run(0.1); need(!f.panel.ignoresMouseEvents, "clicks on him reach him")
    let start = m.feet.x; beside(); m.walk(to: start + 160)
    var sway: [Float] = [], paces: [Float] = []; for _ in 0..<30 { run(0.05); sway.append(who.whole.simdOrientation.act(V3(0, 1, 0)).x); paces.append(level("legL") - level("legR")) }
    snap("walk"); need(m.feet.x > start + 40 && sway.max()! - sway.min()! > 0.05 && paces.max()! > 0.01 && paces.min()! < -0.01, "waddles, lifting one foot and then the other")
    until(.idle); need(abs(m.feet.x - start - 160) < 1, "arrives where he was going"); m.posing = true; run(1); m.posing = false

    // On the floor and on his stump. The chair belongs to people.
    beside(); m.ask(.sit); run(2.5); need(m.mode == .sit && m.sunk > 0.04 && stump.isHidden, "sits on the floor"); snap("sit")
    need(m.overHead(CGPoint(x: m.feet.x, y: m.feet.y + (m.brow - m.sunk) * 280)), "clicks follow his head down")
    m.ask(.yawn); run(1.6); need(who.face.mouth > 1 && !who.joints["mouth"]!.isHidden && m.seated, "yawns without getting up"); snap("yawn"); run(2.2)
    m.ask(.chair); run(4.5); need(m.mode == .chair && !stump.isHidden && f.stage.chair.node.isHidden, "gets up on his stump, with no chair about"); snap("stump")
    need(abs(CGFloat(level("head")) - CGFloat((0.50 + Bram.stump - Bram.under) * who.size)) < 0.02 && m.sunk < 0, "which lifts him"); let tall = level("head")
    m.ask(.chair); run(1.5); need(m.mode != .chair && stump.isHidden && level("head") < tall - 0.03, "gets off it again")
    m.ask(.chair); run(2.5); mouse = CGPoint(x: m.feet.x, y: m.feet.y + (m.brow - m.sunk) * 280)
    f.view.mouseDown(with: event(.leftMouseDown)); mouse.y += 40; f.view.mouseDragged(with: event(.leftMouseDragged)); run(0.6)
    need(m.mode == .held && stump.isHidden, "the stump goes when he is picked up"); snap("held"); f.view.mouseUp(with: event(.leftMouseUp)); run(1.5); need(m.feet.y == floor.minY, "and he lands again")

    // Movements and habits.
    beside(); m.perform(.idle); run(1); let low = paws().map(\.y).max()!
    m.ask(.wave); run(1); need(paws()[0].y > low + 0.2, "waves a paw"); snap("wave"); run(2)
    m.ask(.stretch); run(1.4); need(paws().allSatisfy { $0.y > low + 0.2 }, "stretches both up"); snap("stretch"); run(3)
    for (p, name) in [(Mode.bow, "bow"), (.own, "hug"), (.spin, "spin")] { m.perform(.idle); run(0.6); m.ask(p); run(p == .own ? 3.4 : 1); snap(name); let there = m.mode == p && sound(); run(6); need(there && m.mode != p, "finishes: \(name)") }
    m.perform(.idle); run(0.5); m.ask(.own); run(1.3); let wide = simd_distance(paws()[0], paws()[1]); run(2.1); need(wide > 0.5 && simd_distance(paws()[0], paws()[1]) < 0.2, "opens his arms, then hugs"); run(3)
    need(!Gender.companion.does(.hips) && !Gender.companion.does(.think) && Gender.female.does(.hips), "is not asked for poses that need hands")
    let all = Habit.allCases.filter { $0.suits(.companion) }
    need(Set(m.habits) == Set(all.filter { $0 != .listen && $0 != .popcorn }) && !all.contains(.twirl) && !all.contains(.phone), "has habits of his own")
    for h in all {
        m.perform(.idle); run(h.seated ? 0.3 : 0.8); beside(); m.ask(h); for _ in 0..<60 where m.mode != .habit { run(0.1) }
        let there = m.mode == .habit && m.habit == h && m.seated == h.seated; run(2.4); snap(h.label(.companion))
        need(there && m.mode == .habit && sound(), "habit: \(h.label(.companion))")
        need(who.holding == ([.study, .popcorn, .acorn, .water].contains(h) ? 1 : 0) && f.stage.props.showing == (h == .clock ? 1 : 0), "holds only what he needs: \(h.label(.companion))")
        need(stump.isHidden != h.seated, "on his stump only for quiet things: \(h.label(.companion))")
        run(h.length); need(m.mode != .habit || m.habit != h, "finishes: \(h.label(.companion))")
    }
    m.perform(.idle); run(1.5); need(who.holding == 0 && f.stage.props.showing == 0, "puts everything away")
    let stage = m.feet; m.borrow = { _ in need(false, "is never given a dance made for people"); return nil }
    m.ask(.dance); run(3); need(m.mode == .dance && sound(), "dances his own dance"); snap("dance 1"); run(2.4); snap("dance 2"); run(6); need(m.mode != .dance && m.feet == stage, "and finishes it where he started")
    if let r = Dance.here.first?.load() { m.perform(r); need(m.mode != .routine, "borrowed dances are left to people") }

    // Keeping you company.
    var today = Date(timeIntervalSince1970: 1_800_000_000), rings = 0; m.now = { today }; m.onRing = { rings += 1 }
    m.count(300); run(2.5); need(m.habit == .clock && m.mode == .habit && f.overlay.time == "5:00" && look.notes.timer.contains(f.overlay.line), "holds up the clock for a timer"); snap("Timer")
    today += 301; run(0.1); need(rings == 1 && m.mode == .wave, "waves when time is up"); run(4)
    m.focus(); run(5); need(m.habit == .study && m.mode == .habit && m.seated, "reads while you focus")
    var reading = true; for _ in 0..<90 { run(1); if m.mode != .habit || m.habit != .study { reading = false } }; need(reading, "for as long as you do"); m.stopCounting(); run(2.5); need(who.holding == 0, "and puts the book away")
    var scene = Sight(sounding: [.music]); m.sight = { scene }
    func live(_ s: Sight, _ seconds: Int) { scene = s; for _ in 0..<(seconds * 4) { today += 0.25; run(0.25) } }
    m.perform(.idle); live(scene, 32); need(m.listening && m.doing == .music, "hears your music")
    live(Sight(front: .browser, sounding: [.browser], awake: [.browser]), 60); need(m.habit == .popcorn && m.mode == .habit && who.holding == 1, "brings honey to a film")
    f.overlay.say(""); live(Sight(front: .slides, awake: [.slides]), 40); need(m.mode == .sit && min(m.feet.x - floor.minX, floor.maxX - m.feet.x) < 0.3 * 280 && f.overlay.line.isEmpty, "sits quietly in a corner while you present")
    m.sight = nil; run(2)
    var social = true; m.perform(.idle); run(1); m.feed = { Feed(on: social) }
    for _ in 0..<1300 where !m.scolding { today += 1; run(0.25); if m.mode == .habit { m.perform(.idle) } }
    run(1); need(m.mode == .sulk && who.whole.simdOrientation.act(V3(0, 0, 1)).z < -0.8, "turns his mossy back after too much scrolling"); snap("sulk"); social = false; run(5.5); need(m.mode != .sulk, "and forgives you"); m.feed = nil; run(2)

    // Pressing the button of a window you closed.
    var touched = false; let starry = m.onPoke, button = CGPoint(x: floor.minX + 316, y: floor.minY + 684); m.onPoke = { touched = true }; m.tricks = [.flip]
    m.sight = { Sight() }; m.place(CGPoint(x: floor.minX + 900, y: floor.minY), falling: false); run(0.6); m.shut(at: button); run(0.25); need(m.mode == .dash, "runs to where the button was"); snap("Run over")
    for _ in 0..<600 where !touched { run(1.01 / 60) }; run(4.01 / 60)
    if let a = m.aim { let p = paws()[a.facing > 0 ? 0 : 1]; need(hypot(Float(m.feet.x - button.x) + p.x * 280, Float(m.feet.y - button.y) + p.y * 280) < 16, "jumps and touches it with a paw") } else { need(false, "jumps and touches it with a paw") }
    snap("Press"); run(2.5); need(m.feet.y == floor.minY, "and lands again"); m.sight = nil; m.onPoke = starry; m.perform(.idle); run(1)

    for (trick, spot, name) in [(Poke.Trick.slide, CGPoint(x: floor.minX + 700, y: floor.minY + 250), "Slide"), (.stairs, button, "Stairs"), (.ball, button, "Throw"), (.portal, button, "Portal"), (.windows, button, "Window hop")] {
        m.panes = { _ in [Pane(id: 21, frame: CGRect(x: floor.minX + 520, y: floor.minY + 60, width: 420, height: 300))] }; m.sight = { Sight() }; m.tricks = [trick]; m.place(CGPoint(x: floor.minX + (trick == .slide ? 100 : 1100), y: floor.minY), falling: false); run(0.6); m.shut(at: spot); touched = false; m.onPoke = { touched = true }
        for _ in 0..<400 where m.mode != .poke { run(1.01 / 60) }; run(0.18); snap(name); let right = m.aim?.trick == trick; run(3); need(right && touched && sound() && m.feet.y == floor.minY && m.ball == nil, "gets to a button his other ways: \(name)")
    }
    m.panes = nil; m.sight = nil; m.onPoke = starry; m.tricks = Poke.Trick.allCases; m.perform(.idle); run(1)

    // Windows to climb.
    let wide_ = Pane(id: 1, frame: CGRect(x: floor.minX + 100, y: floor.minY + 100, width: 1200, height: 420)); var house = [wide_]
    m.perform(.idle); run(1.5); beside(); m.panes = { _ in house }; need(m.climb(), "finds a window"); until(.hang); need(m.mode == .hang, "jumps up and hangs from it"); run(0.8)
    need(abs(CGFloat(paws()[0].y) * 280 + m.feet.y - wide_.frame.maxY) < 25, "his paws are on its edge"); snap("Hang")
    until(.ledge); run(2.5); need(m.mode == .ledge && stump.isHidden && abs(m.feet.y + m.rest - wide_.frame.maxY) < 2, "sits down on the edge"); snap("Ledge")
    var kicks: [Float] = [], heights: [Float] = []; for _ in 0..<60 { run(0.05); kicks.append(who.joints["legL"]!.simdEulerAngles.x); heights.append(level("hips")) }
    need(kicks.max()! - kicks.min()! > 0.3 && heights.max()! - heights.min()! < 0.012, "swings his feet and nothing else")
    let was = m.feet; house = [Pane(id: 1, frame: wide_.frame.offsetBy(dx: 60, dy: -50))]; run(0.2); need(abs(m.feet.x - was.x - 60) < 1 && abs(m.feet.y - was.y + 50) < 2, "rides along when it moves")
    m.ask(.bow); until(.bow, 100); need(m.mode == .bow && m.feet.y == floor.minY, "comes down first when asked for something else"); run(3)
    _ = m.climb(); until(.ledge); run(1); house = []; run(0.1); need(m.mode == .fall, "falls when it is closed"); run(1.5); m.panes = nil
    m.now = { Date() }; m.onRing = {}; m.late = false; m.memory = Memory()

    // Touch.
    m.perform(.idle); run(1); let before = m.pats
    for i in 0..<40 { mouse = CGPoint(x: m.feet.x + (i % 8 < 4 ? -22 : 22), y: m.feet.y + m.brow * 280); run(0.04) }
    need(m.pats > before && who.face.happy && !who.joints["gladL"]!.isHidden, "rubbing his head is a pat"); snap("pat"); run(2.2); m.perform(.idle)
    mouse = CGPoint(x: m.feet.x, y: m.feet.y + 90); click(); run(0.12); need(m.mode == .fall, "a click makes him jump"); run(1)
    // Left alone he dozes off, on the floor and not on his stump.
    mouse = CGPoint(x: -29900, y: -29200); var waited = 0; while m.mode != .sleep && waited < 420 { run(1); waited += 1 }
    need(m.mode == .sleep && m.seated && !m.onChair && stump.isHidden, "falls asleep on the floor when left alone"); run(2); snap("sleep")
    var inside = true; m.perform(.idle); for _ in 0..<200 { run(1); if !floor.contains(CGPoint(x: m.feet.x, y: m.feet.y + 1)) || !sound() || m.mode == .routine || !look.gender.does(m.mode) { inside = false } }
    need(inside, "keeps to the screen and to his own movements"); m.borrow = { _ in nil }

    // Changing into people and back, and dressing him.
    m.perform(.idle); beside(); run(1); let place = m.feet; var changed = true
    for next in [Look.original, .bram, .rei, .bram] { m.become(next); run(1.5); if f.stage.style != next.style || (f.stage.companion != nil) != (next == .bram) || f.stage.scene.rootNode.childNodes.count != 5 || m.feet != place { changed = false } }
    need(changed, "changes into people and back on the spot")
    m.become(.original); run(1); m.ask(Habit.study); run(4); need(f.stage.props.showing > 0, "a person at the desk"); m.become(.bram); run(0.05); need(f.stage.props.showing == 0 && f.stage.chair.node.isHidden, "leaves no desk or chair behind for him"); run(2)
    m.ask(.chair); run(2.5); m.become(.mira); run(2); need(f.stage.companion == nil && m.mode != .fall, "can change while on his stump"); m.become(.bram); run(1.5)
    var s = look.style; let same = f.stage.being; s.height = .tall; m.wear(s); need(f.stage.being === same && f.stage.being.root.simdScale.x > 0.93, "grows without a new build")
    s.topColour = .cream; s.skirtColour = .pink; s.scarf = true; m.posing = true; m.wear(s); run(0.5); need(f.stage.being !== same && f.stage.style == s, "wears other colours and a scarf"); snap("colours")
    var hat = s; hat.hair = .buns; hat.top = .hoodie; need(hat.build == s.build, "clothes for people change nothing on him")
    need((0..<30).allSatisfy { _ in let x = Style.surprise(.companion); return x.gender == .companion && x.nature.gender == .companion }, "a surprise for him is still a companion")
    for _ in 0..<3 { m.wear(.surprise(.companion)); run(0.2) }; need(f.stage.companion != nil && f.stage.scene.rootNode.childNodes.count == 5, "and it works"); m.posing = false
    let kept = try! JSONEncoder().encode(s); need((try? JSONDecoder().decode(Style.self, from: kept)) == s, "is there next time")
    func mixed(_ g: Gender, _ n: Look) -> Style { var x = n.style; x.gender = g; x.nature = n; return try! JSONDecoder().decode(Style.self, from: JSONEncoder().encode(x)) }
    need(mixed(.companion, .pip).nature == .bram && mixed(.female, .bram).nature == .original, "a preset cannot give a creature a person's ways, or the other way round")
    m.wear(look.style); run(0.5)
}
