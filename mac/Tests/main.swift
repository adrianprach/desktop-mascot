import AppKit
import SceneKit
import simd
// Drives the real window off screen with a pretend pointer. Usage: test OUTPUT.png [character]
_ = NSApplication.shared
let floor = CGRect(x: -30000, y: -30000, width: 1400, height: 900)
var mouse = CGPoint(x: -29900, y: -29200)
let look = CommandLine.arguments.count > 2 ? Look(rawValue: CommandLine.arguments[2])! : .original
let f = Floater(height: 280, look: look), m = f.mascot
f.pointer = { mouse }; f.areaFor = { _ in floor }; f.screenFor = { _ in floor }
var failures = 0
func need(_ ok: Bool, _ what: String) { print(ok ? "ok:   " : "FAIL: ", what); if !ok { failures += 1 } }
func run(_ seconds: Float) { for _ in 0..<Int(seconds * 60) { f.tick(1 / 60) } }
func event(_ t: NSEvent.EventType) -> NSEvent { NSEvent.mouseEvent(with: t, location: .zero, modifierFlags: [], timestamp: 0, windowNumber: 0, context: nil, eventNumber: 0, clickCount: 1, pressure: 1)! }
var shots: [(String, CGImage)] = []
func snap(_ name: String) { shots.append((name, f.stage.image(520, 430))) }
func click() { f.view.mouseDown(with: event(.leftMouseDown)); f.view.mouseUp(with: event(.leftMouseUp)) }

m.place(CGPoint(x: -29300, y: -29600), falling: true)
run(0.15); need(m.mode == .fall, "drops in from above"); snap("fall")
run(1.0); need(m.mode == .idle && m.feet.y == floor.minY, "lands on the floor")
mouse = CGPoint(x: m.feet.x + 500, y: m.feet.y + 500); run(1); need(m.pose.headYaw > 0.2 && m.pose.headPitch < -0.1, "looks up at a pointer on the right"); snap("look right")
need(f.panel.ignoresMouseEvents, "clicks beside her pass through to other apps")
mouse = CGPoint(x: m.feet.x - 500, y: m.feet.y + 100); run(1); need(m.pose.headYaw < -0.2, "looks left"); snap("look left")
mouse = CGPoint(x: m.feet.x, y: m.feet.y + 130); run(0.1); need(!f.panel.ignoresMouseEvents, "clicks on her reach her")
let tall = CGFloat(look.style.height.scale)   // they are not all the same height
let start = m.feet.x
m.walk(to: start + 200); run(0.6); snap("walk 1"); run(0.3); snap("walk 2"); run(0.3); snap("walk 3")
need(m.mode == .walk && m.feet.x > start + 40 && m.pose.yaw > 1, "turns and walks right")
run(3); need(abs(m.feet.x - start - 200) < 1, "arrives where she was going")
m.walk(to: start); run(0.8); need(m.pose.yaw < -1, "turns and walks left"); snap("walk left"); run(3)
m.perform(.idle)
var leans: [Float] = []
for _ in 0..<40 { run(1); if m.mode != .idle { m.perform(.idle) }; leans.append(m.pose.tilt) }
need(leans.max()! > 0.02 && leans.min()! < -0.02, "shifts her weight from one leg to the other")
m.perform(.idle); run(1); need(m.mode != .idle || (look == .mira ? m.pose.armOut[0] < 0 && m.pose.armOut[1] > 0.5 : m.pose.armOut.max() < 0), look == .mira ? "stands with one hand on her hip" : "arms hang loosely by her sides")
m.walk(to: start); run(2)
m.perform(.wave); run(1); snap("wave")
m.perform(.stretch); run(1.4); snap("stretch")
m.perform(.spin); run(0.55); snap("spin"); run(1); need(m.mode != .spin, "finishes a spin")
m.perform(.idle); run(1)
// Sitting, yawning and dancing.
let spot = m.feet.x
mouse = CGPoint(x: spot, y: m.feet.y + m.brow * 280); need(m.over(mouse), "her head is in reach standing up")
mouse = CGPoint(x: spot + 300, y: m.feet.y + 60)
m.ask(.sit); run(0.5); snap("sitting down"); run(1.5); need(m.mode == .sit && m.sunk > 0.29 * tall, "kneels down"); snap("sit")
need(!m.over(CGPoint(x: spot, y: m.feet.y + 0.9 * tall * 280)) && m.overHead(CGPoint(x: spot, y: m.feet.y + 0.57 * tall * 280)), "clicks follow her head down")
m.ask(.yawn); run(1.6); need(m.face.mouth > 1 && m.face.lid == 1 && m.sunk > 0.29 * tall, "yawns without getting up"); snap("sleepy sit")
run(2.2); need(m.mode == .sit, "goes on sitting after a yawn")
let fond = m.pats
for i in 0..<40 { mouse = CGPoint(x: spot + (i % 8 < 4 ? -22 : 22), y: m.feet.y + 0.6 * tall * 280); run(0.04) }
need(m.pats > fond && m.mode == .sit, "stays sitting when patted"); mouse.x += 300; run(2.2)
m.ask(.sit); run(1.2); need(m.mode == .idle && m.sunk == 0, "gets back up")
m.ask(.sit); run(1.5); mouse = CGPoint(x: spot, y: m.feet.y + 0.57 * tall * 280)
f.view.mouseDown(with: event(.leftMouseDown)); mouse.y += 40; f.view.mouseDragged(with: event(.leftMouseDragged))
m.ask(.dance); run(0.6); need(m.mode == .held && m.sunk == 0, "can be picked up while sitting"); f.view.mouseUp(with: event(.leftMouseUp)); run(1.5)
mouse = CGPoint(x: m.feet.x + 300, y: m.feet.y + 60); run(0.5)
// At a screen's edge the window stays on that screen and she slides inside it.
for x in [floor.minX, floor.maxX] {
    m.place(CGPoint(x: x, y: floor.minY), falling: false); run(0.3)
    let w = f.panel.frame, seen = w.minX + f.view.frame.midX
    need(w.minX >= floor.minX - 0.5 && w.maxX <= floor.maxX + 0.5, "her window never hangs over onto the next screen")
    need(abs(seen - m.feet.x) < 1.5 && f.overlay.frame.origin == f.view.frame.origin, "she is still drawn where she stands")
}
m.place(CGPoint(x: floor.midX, y: floor.minY), falling: false); run(0.3)
// On a chair.
let chair = f.stage.chair.node
need(chair.isHidden, "no chair until she wants one")
m.ask(.chair); run(0.2); need(!chair.isHidden && m.sunk == 0, "the chair is there before she sits"); run(2)
need(m.mode == .chair && abs(m.sunk - 0.227 * tall) < 0.01, "sits on the chair"); snap("chair")
for i in 0..<2 {
    let hip = f.stage.body.thigh[i].simdWorldPosition, knee = f.stage.body.shin[i].simdWorldPosition
    need(abs(hip.y - knee.y) < 0.03 && simd_distance(hip, knee) > 0.1, "her thigh lies level on the seat")
    need(abs(hip.y - Chair.top) < 0.06, "her weight is on the cushion")
}
let soles = f.stage.body.foot.map { $0.simdWorldPosition.y }
need(soles.allSatisfy { abs($0 - 0.085) < 0.03 }, "her feet reach the floor")
m.ask(.yawn); run(4.2); need(m.mode == .chair && !chair.isHidden, "stays on the chair for a yawn")
m.ask(.sit); run(3.5); need(m.mode == .sit && m.sunk > 0.29 * tall && chair.isHidden, "gets up to kneel on the floor instead")
m.ask(.chair); run(3.5); need(m.mode == .chair && abs(m.sunk - 0.227 * tall) < 0.01 && !chair.isHidden, "and back to the chair")
mouse = CGPoint(x: m.feet.x, y: m.feet.y + (m.brow - m.sunk) * 280); need(m.over(mouse), "her head is in reach on the chair")
f.view.mouseDown(with: event(.leftMouseDown)); mouse.y += 40; f.view.mouseDragged(with: event(.leftMouseDragged)); run(0.6)
need(m.mode == .held && chair.isHidden && m.sunk == 0, "the chair goes when she is picked up"); f.view.mouseUp(with: event(.leftMouseUp)); run(1.5)
mouse = CGPoint(x: m.feet.x + 300, y: m.feet.y + 60); m.perform(.idle); run(0.5)
m.ask(.chair); run(2); m.ask(.chair); run(1.5); need(m.mode != .chair && chair.isHidden, "stands up and the chair goes")
for (p, name) in [(Mode.bow, "bow"), (.think, "think"), (.hips, "hands on hips"), (.behind, "hands behind back"), (.own, "her own pose")] {
    m.perform(.idle); run(0.6); m.ask(p); run(1.3); snap(name); let there = m.mode == p; run(6); need(there && m.mode != p, "finishes: \(name)")
}
// Little habits, with whatever she holds.
let props = f.stage.props; mouse = CGPoint(x: m.feet.x + 300, y: m.feet.y + 60)
for h in Habit.allCases {
    m.perform(.idle); run(h.seated ? 0.3 : 0.8); m.ask(h); var waited: Float = 0
    while m.mode != .habit && waited < 6 { run(0.1); waited += 0.1 }
    let there = m.mode == .habit && m.habit == h && m.seated == h.seated; run(2.4); snap(h.label)
    let b = f.stage.body, hands = b.hand.map { $0.simdWorldPosition / b.size }
    need(there && m.mode == .habit && hands.allSatisfy { $0.x.isFinite && $0.y > 0.2 && $0.y < 1.15 }, "habit: \(h.label)")
    need(props.showing == [.phone, .can, .turn, .examine, .paper, .clock].filter { $0 == h }.count + (h.desk ? 1 : 0) + (h == .pen || h == .study ? 2 : 0), "holds only what she needs: \(h.label)")
    if h.desk { need(hands.contains { $0.y > Props.top && $0.y < Props.top + 0.30 } && hands.allSatisfy { $0.y > Props.top }, "her hands stay above the desk: \(h.label)") }
    run(h.length); need(m.mode != .habit || m.habit != h, "finishes: \(h.label)")
}
m.ask(Habit.pen); run(3); m.perform(.idle); run(1.5); need(props.showing == 0 && m.sunk == 0, "puts everything away and stands up")
m.ask(Habit.prop); run(3.5); mouse = CGPoint(x: m.feet.x, y: m.feet.y + (m.brow - m.sunk) * 280)
f.view.mouseDown(with: event(.leftMouseDown)); mouse.y += 40; f.view.mouseDragged(with: event(.leftMouseDragged)); run(0.6)
need(m.mode == .held && props.showing == 0, "the desk goes when she is picked up"); f.view.mouseUp(with: event(.leftMouseUp)); run(1.5); mouse = CGPoint(x: m.feet.x + 300, y: m.feet.y + 60)
// She lowers her newspaper for a pointer that comes close.
m.perform(.idle); run(1); m.ask(Habit.paper); run(4)
func grip() -> Float { f.stage.body.hand[0].simdWorldPosition.y }
let reading = grip(); mouse = CGPoint(x: m.feet.x + 90, y: m.feet.y + (m.brow - m.sunk) * 280); run(1.5)
need(m.habit == .paper && m.mode == .habit && grip() < reading - 0.02, "lowers her newspaper to look at you"); snap("Peek"); mouse = CGPoint(x: m.feet.x + 300, y: m.feet.y + 60); run(2.5)
need(grip() > reading - 0.02 || m.mode != .habit, "and goes back to reading")
// Keeping time, on a clock the test moves by hand.
need(Countdown.read("10") == 600 && Countdown.read(" 1:30 ") == 90 && Countdown.read("0:05") == 5, "reads minutes, and minutes with seconds")
need(["", "0", "-5", "abc", "1:75", ":", "1:2:3", "700", "1.5", "٣"].allSatisfy { Countdown.read($0) == nil }, "turns down what is not a time")
need(Countdown.words(65) == "1:05" && Countdown.words(3725) == "1:02:05" && Countdown.words(0.2) == "0:01", "writes the time left")
var today = Date(timeIntervalSince1970: 1_800_000_000), rings = 0
m.now = { today }; m.onRing = { rings += 1 }
func pass(_ s: TimeInterval) { today += s; run(0.1) }
m.perform(.idle); run(1); m.count(300); run(2.5); need(m.habit == .clock && m.mode == .habit && f.overlay.time == "5:00", "shows the clock when a timer starts"); snap("Timer")
pass(100); need(f.overlay.time == "3:20" && rings == 0, "counts down by the real clock")
m.perform(.idle); run(0.5); pass(192); run(1); need(m.mode == .habit && m.habit == .clock && m.lastMoments, "holds the clock for the last seconds"); run(12); need(m.mode == .habit && m.habit == .clock, "and keeps holding it until they are over")
pass(20); need(rings == 1 && m.countdown == nil && m.mode == .wave && f.overlay.time == nil, "waves when time is up"); run(4)
m.chatty = false; m.count(5); pass(6); need(rings == 2 && look.notes.ring.contains(f.overlay.line), "says so even with speech bubbles off"); m.chatty = true; run(4)
m.count(300); m.stopCounting(); pass(400); need(rings == 2 && m.countdown == nil, "a stopped timer stays quiet"); m.perform(.idle); run(1)
m.focus(); run(4); need(m.focusing && m.mode == .habit && m.habit == .study && m.seated, "sits down to study with you"); snap("Focus")
var atDesk = true; run(1); for _ in 0..<90 { run(1); if m.mode != .habit || !m.habit.desk { atDesk = false } }; need(atDesk && props.showing >= 1, "stays at her desk while you work")
for i in 0..<40 { mouse = CGPoint(x: m.feet.x + (i % 8 < 4 ? -22 : 22), y: m.feet.y + (m.brow - m.sunk) * 280); run(0.04) }
mouse = CGPoint(x: m.feet.x + 300, y: m.feet.y + 60); run(6); need(m.mode == .habit && m.habit.desk, "goes back to work after a pat")
m.ask(.wave); run(8); need(m.mode == .habit && m.habit.desk, "and after waving")
pass(Countdown.focus + 1); need(rings == 3 && m.countdown?.kind == .rest && m.mode == .stretch, "calls a break and stretches")
pass(Countdown.rest + 1); need(rings == 4 && m.focusing, "and starts again after it"); run(4); need(m.mode == .habit && m.habit.desk, "back at her desk")
m.stopCounting(); run(2); need(m.countdown == nil && m.sunk == 0 && props.showing == 0, "puts the desk away when you stop")
m.focusLength = 45 * 60; m.restLength = 600; m.focus(); let longer = m.countdown?.length; m.countdown!.ends = m.now(); m.watch()
need(longer == 2700 && m.countdown?.kind == .rest && m.countdown?.length == 600, "keeps the focus and break lengths you choose")
m.stopCounting(); m.focusLength = Countdown.focus; m.restLength = Countdown.rest; m.perform(.idle); run(2)
// Noticing your day, once for each thing.
var utc = Calendar(identifier: .gregorian); utc.timeZone = TimeZone(identifier: "UTC")!
func at(_ day: Int, _ hour: Int, _ minute: Int = 0) -> Date { utc.date(from: DateComponents(year: 2027, month: 3, day: day, hour: hour, minute: minute))! }
func see(_ now: Date, away: TimeInterval = 0, battery: Int? = nil, plugged: Bool = true) -> String? {
    m.perform(.idle); f.overlay.say(""); m.notice(Senses(now: now, away: away, battery: battery, plugged: plugged, calendar: utc)); return f.overlay.line.isEmpty ? nil : f.overlay.line
}
let notes = look.notes; m.memory = Memory()
func among(_ s: String?, _ l: [String]) -> Bool { s.map(l.contains) ?? false }
need(among(see(at(1, 8)), notes.morning) && see(at(1, 8, 1)) == nil, "says good morning once")
need(see(at(1, 8, 12), away: 700) == nil && among(see(at(1, 8, 13)), notes.back) && see(at(1, 8, 14)) == nil, "welcomes you back, but not while you are away")
need(among(see(at(1, 8, 40)), notes.back), "welcomes you back after the Mac was asleep")
need(among(see(at(1, 8, 41), battery: 18, plugged: false), notes.battery) && see(at(1, 8, 42), battery: 17, plugged: false) == nil, "asks once for a charger")
need(among(see(at(1, 8, 43), battery: 17), notes.charged) && see(at(1, 8, 44), battery: 18) == nil, "and is glad of it")
m.memory.last = at(1, 23, 9); need(among(see(at(1, 23, 10)), notes.night) && m.late && see(at(1, 23, 11)) == nil, "tells you when it is late")
m.memory.last = at(2, 0, 9); need(see(at(2, 0, 10)) == nil, "but not again after midnight")
m.memory.last = at(2, 7, 9); need(among(see(at(2, 7, 10)), notes.morning) && !m.late, "and says good morning the next day")
m.focus(); run(3); f.overlay.say(""); m.memory = Memory(); m.notice(Senses(now: at(3, 8), away: 0, battery: nil, plugged: true, calendar: utc)); need(f.overlay.line.isEmpty && m.mode == .habit, "does not interrupt your work"); m.stopCounting()
m.now = { Date() }; m.onRing = {}; m.late = false; m.memory = Memory()
m.perform(.idle); run(1); m.walk(to: spot); run(4); m.perform(.idle)
m.ask(.yawn); run(1.6); snap("yawn"); run(2.2); need(m.mode == .idle, "finishes a yawn")
let stage = m.feet
m.ask(.dance); run(2.3); snap("dance 1"); run(3.0); snap("dance 2"); run(3.6); snap("dance 3"); run(1.4); snap("dance end"); run(1)
need(m.mode != .dance && m.feet == stage, "finishes a dance where she started")
// The extra joints are really used.
var used = SIMD4<Float>(repeating: 0), toes: Float = 0
if let d = Dance.here.first, let r = d.load() {
    m.perform(.idle); run(0.5); m.perform(r)
    for _ in 0..<Int(r.length * 10) {
        run(0.1); let b = f.stage.body
        used = simd_max(used, SIMD4(b.waist.simdOrientation.angle, b.neck.simdOrientation.angle, b.collar[0].simdOrientation.angle, abs(b.helpers.first.map { ($0.arm[0].simdOrientation.inverse * b.upperArm[0].simdOrientation).angle } ?? 0)))
        toes = max(toes, b.toe[0].simdOrientation.angle)
    }
    need(used.min() > 0.02 && toes > 0.05, "back, neck, shoulders, arm twist and toes all move in a dance")
    m.perform(.idle); run(1.5)
}
// A dance borrowed from Tsukisoi, when it is on this Mac.
for (n, d) in Dance.here.enumerated() {
    let began = Date(), r = d.load()
    need(r != nil && Date().timeIntervalSince(began) < 1, "reads \(d.title) quickly")
    guard let r else { continue }
    let turns = stride(from: Float(0), to: r.length / Float(d.rounds) - 0.05, by: 1 / 30).map { r.at($0) }
    need(zip(turns, turns.dropFirst()).allSatisfy { a, b in (0..<4).allSatisfy { abs(b.wound[$0] - a.wound[$0]) < abs(Stance.short(b.twist - a.twist)[$0]) + 0.45 } } && turns.allSatisfy { max($0.wound.max(), -$0.wound.min()) < 6.5 }, "sleeves twist smoothly in \(d.title)")
    if let f = d.face, FileManager.default.isReadableFile(atPath: Dance.faces.appendingPathComponent(f).path) { need(r.hasFace, "has the expressions made for \(d.title)") }
    let grips = stride(from: Float(0), to: r.length, by: 0.5).map { r.at($0).fingers }
    need(grips.allSatisfy { $0.count == 12 && $0.allSatisfy { v in abs(v.x) < 2 && abs(v.y) < 2 && abs(v.z) < 2 && abs(v.w) < 2 } } && grips.contains { $0 != Stance.open }, "fingers follow \(d.title) without bending too far")
    if d.long { need(r.length > 60, "\(d.title) is a whole song") }
    m.perform(.idle); run(0.5); m.perform(r); run(r.length * 0.3); snap("\(d.title) 1"); run(r.length * 0.3); snap("\(d.title) 2"); need(m.mode == .routine, "dances along to it")
    run(r.length * 0.4 + 1.5); need(m.mode != .routine && m.feet == stage, "finishes it where she started")
    if n == 0 {
        m.borrow = { _ in r }; m.perform(.idle); m.ask(.dance); need(m.mode == .routine, "Dance picks from the library"); m.borrow = { _ in nil }
        run(1); m.ask(.idle); run(1); need(m.mode != .routine && m.feet == stage, "stops dancing when asked"); m.perform(r)
        run(2); m.become(look == .bob ? .buns : .bob); run(1.5); m.become(look); run(1.5)
        need(m.feet == stage && m.mode != .fall, "can change character while dancing")
    }
}
m.perform(.idle)
let before = m.pats
for i in 0..<40 { mouse = CGPoint(x: m.feet.x + (i % 8 < 4 ? -22 : 22), y: m.feet.y + 0.9 * tall * 280); run(0.04) }
need(m.pats > before, "rubbing her head is a pat"); snap("pat")
mouse = CGPoint(x: m.feet.x, y: m.feet.y + 120); run(2.2); m.perform(.idle)
click(); run(0.12); need(m.mode == .fall, "a click makes her jump"); snap("poke"); run(1)
mouse = CGPoint(x: m.feet.x, y: m.feet.y + 0.9 * tall * 280)
f.view.mouseDown(with: event(.leftMouseDown))
for _ in 0..<20 { mouse.x += 14; mouse.y += 14; f.view.mouseDragged(with: event(.leftMouseDragged)); run(0.02) }
need(m.mode == .held && m.feet.y > floor.minY + 60, "dragging picks her up"); snap("carried")
f.view.mouseUp(with: event(.leftMouseUp)); run(0.02); need(m.mode == .fall, "letting go drops her"); 
while m.mode == .fall { run(0.02) }; run(0.06); snap("landing"); run(1)
need(m.feet.y == floor.minY, "lands again")
m.perform(.idle); mouse = CGPoint(x: m.feet.x, y: m.feet.y + 120)
for _ in 0..<4 where m.mode != .sulk { run(0.9); mouse.x = m.feet.x; if m.mode != .idle { m.perform(.idle) }; click() }
need(m.mode == .sulk, "too many pokes and she turns her back"); run(1.2); snap("sulk")
run(6); mouse = CGPoint(x: -29900, y: -29200)
var waited: Float = 0
while m.mode != .sleep && waited < 420 { run(1); waited += 1 }
need(m.mode == .sleep && m.onChair && m.seated && !chair.isHidden, "takes a chair and falls asleep when left alone"); run(2); snap("sleep")
var inside = true
m.perform(.idle)
for _ in 0..<300 { run(1); if !floor.contains(CGPoint(x: m.feet.x, y: m.feet.y + 1)) { inside = false } }
need(inside, "never wanders off the screen in five minutes")

// Changing into everyone else and back, standing and sitting.
m.perform(.idle); mouse = CGPoint(x: m.feet.x + 300, y: m.feet.y + 60); run(1)
let place = m.feet, others = Look.allCases.filter { $0 != look } + [look]
var changed = true
for next in others { m.become(next); run(1.5); if f.stage.style != next.style || f.stage.scene.rootNode.childNodes.filter({ $0 === f.stage.body.root }).count != 1 || m.feet != place { changed = false } }
need(changed && f.stage.style == look.style && f.stage.scene.rootNode.childNodes.count == 5, "changes into every character on the spot")
m.ask(.sit); run(2); m.become(others[0]); run(1.5); need(m.sunk == 0 && m.mode != .fall, "can change while sitting"); m.become(look); run(1.5)

// Any part goes with any other, and a new face does not need a new build.
var mix = look.style; mix.hair = .buns; mix.top = .duffle; mix.bottom = .trousers; mix.headwear = .beanie; mix.scarf = true; mix.legs = .short; mix.shoes = .boots; mix.topColour = .wine; mix.height = .tall
m.posing = true; m.wear(mix); run(1); need(f.stage.style == mix && m.mode == .idle, "wears a mix of parts"); snap("mix")
let same = f.stage.body; mix.eyes = .bright; mix.mouth = .cat; mix.nature = .bob; mix.height = .short; m.wear(mix)
need(f.stage.body === same && f.stage.style == mix, "changes her face, height and personality without a new build")
let was = m.feet; run(30); need(m.mode == .idle && m.feet == was, "stays put while being customised"); m.posing = false
var odd = true
for _ in 0..<6 { let s = Style.surprise(); m.wear(s); run(0.2); if f.stage.style != s || f.stage.scene.rootNode.childNodes.count != 5 { odd = false } }
need(odd, "surprise looks all work"); m.wear(look.style); run(0.5)
// Settings are kept, and the login switch always shows what macOS says.
do {
    struct No: Error {}
    let own = "desktop-mascot-settings-\(look.rawValue)", d = UserDefaults(suiteName: own)!; d.removePersistentDomain(forName: own)
    var on = false, refuse = false, changes = 0
    let login = Preferences.Login(isOn: { on }, set: { if refuse { throw No() }; on = $0 }, waiting: { false })
    let p = Preferences(d, login: login); p.changed = { changes += 1 }
    need(p.height == 280 && p.chatty && p.notices && p.focus == 25 && p.rest == 5 && p.chime && !p.login && p.isNew, "settings start as before")
    p.height = 380; p.chatty = false; p.notices = false; p.focus = 45; p.rest = 10; p.chime = false; p.welcomed()
    let q = Preferences(d, login: login)
    need(changes == 6 && q.height == 380 && !q.chatty && !q.notices && q.focus == 45 && q.rest == 10 && !q.chime && !q.isNew, "settings are there next time")
    p.openAtLogin(true); need(p.login && p.loginNote == nil, "opens at login when asked")
    refuse = true; p.openAtLogin(false); need(p.login && p.loginNote != nil, "says so when macOS refuses")
    d.removePersistentDomain(forName: own); d.set("bob", forKey: "look"); need(!Preferences(d, login: login).isNew, "does not welcome someone who already has a character")
    d.removePersistentDomain(forName: own)
}
// Presets survive a restart. A settings file of their own keeps the user's safe.
let suite = "desktop-mascot-test-\(look.rawValue)", settings = UserDefaults(suiteName: suite)!; settings.removePersistentDomain(forName: suite)
settings.set("bob", forKey: "look"); need(Closet(settings).worn == Look.bob.style, "keeps the character chosen before presets existed")
var pips = Look.mira.style; pips.nature = .pip
func reopened() -> Look { Closet(settings).worn.nature }
settings.removeObject(forKey: "miraHerself"); Closet(settings).worn = pips; let moved = reopened(); Closet(settings).worn = pips
need(moved == .mira && reopened() == .pip, "a Mira saved with Pip's ways gets her own once, and may be given Pip's again")
let closet = Closet(settings); need(closet.save(" Mine ", mix) && closet.save("Other", look.style) && !closet.save(Look.blazer.label.lowercased(), mix) && !closet.save("  ", mix), "saves presets, but not over the five or without a name")
closet.worn = mix; need(Closet(settings).saved == [Preset(name: "Mine", style: mix), Preset(name: "Other", style: look.style)] && Closet(settings).worn == mix, "presets and her last look are there next time")
closet.save("mine", look.style); need(Closet(settings).saved.count == 2 && Closet(settings).saved[0].style == look.style, "saving under the same name replaces it")
settings.set((settings.array(forKey: "presets") ?? []) + [Data("broken".utf8)], forKey: "presets"); need(Closet(settings).saved.count == 2, "one unreadable preset does not lose the rest")
let old = try! JSONSerialization.jsonObject(with: JSONEncoder().encode(mix)) as! [String: Any]
need((try? JSONDecoder().decode(Style.self, from: JSONSerialization.data(withJSONObject: old.filter { !["headwear", "bottom", "topPattern"].contains($0.key) })))?.top == .duffle, "opens presets saved before newer parts existed")
closet.remove("Mine")
need(Set(Closet.starters.map { $0.name.lowercased() }).count == Closet.starters.count, "ready-made outfits have names of their own")
let mira = Closet.starters.first { $0.name == "Mira" }!.style; m.wear(mira); run(0.5); need(f.stage.style == mira && mira.nature == .mira && mira.hairColour == .gold, "Mira is ready to pick"); snap("Mira"); m.wear(look.style); run(0.5)
// Every cut, tie and fringe builds, bare-headed and under a hat.
let shareOfHair = Look.allCases.firstIndex(of: look)!
for (i, tie) in Tied.allCases.enumerated() where i % Look.allCases.count == shareOfHair {
    for k in 0..<4 {
        var s = look.style; s.tied = tie; s.hair = Hair.allCases[(i * 3 + k * 5 + shareOfHair) % Hair.allCases.count]; s.fringe = Fringe.allCases[(i + k) % Fringe.allCases.count]; s.headwear = k % 2 == 0 ? .none : .beanie
        let made = Body(s); made.hold(Stance(), grounded: true)
        var points = 0, sound = true
        made.root.enumerateHierarchy { n, _ in for g in n.geometry?.sources(for: .vertex) ?? [] { points += g.vectorCount }; if !n.boundingSphere.radius.isFinite { sound = false } }
        need(points > 20000 && sound, "wears \(s.hair.label), \(s.fringe.label), \(tie.label)\(k % 2 == 0 ? "" : " under a hat")")
    }
}
need((try? JSONDecoder().decode(Style.self, from: JSONSerialization.data(withJSONObject: ["hair": "bob"])))?.tied == .original, "opens presets saved before hair could be tied")
func older(_ hair: String) -> Style? { try? JSONDecoder().decode(Style.self, from: JSONSerialization.data(withJSONObject: ["hair": hair])) }
need(older("original")?.tufts == true && older("bob")?.tufts == false, "older presets keep or lack the double cowlick as before")
// Every garment builds and shows. The five test runs share them out.
let share = Look.allCases.firstIndex(of: Look(rawValue: CommandLine.arguments.count > 2 ? CommandLine.arguments[2] : "original") ?? .original)!
for (i, t) in Top.allCases.enumerated() where i % 5 == share {
    for (k, b) in Bottom.allCases.enumerated() {
        var s = Look.allCases[(i + k) % 5].style; s.top = t; s.bottom = b; s.topPattern = Pattern.allCases[(i + k) % Pattern.allCases.count]; s.bottomPattern = Pattern.allCases[(i + 2 * k) % Pattern.allCases.count]
        s.headwear = Headwear.allCases[(i * 3 + k) % Headwear.allCases.count]; s.glasses = k == 0; s.scarf = k == 1; s.apron = k == 2
        let made = Body(s); made.hold(Stance(), grounded: true)
        var points = 0, sound = true
        made.root.enumerateHierarchy { n, _ in
            for source in n.geometry?.sources(for: .vertex) ?? [] { points += source.vectorCount }
            let r = n.boundingSphere.radius; if !r.isFinite { sound = false }
        }
        need(points > 20000 && sound, "wears \(t.label) with \(b.label)")
    }
}; need(Closet(settings).saved.map(\.name) == ["Other"], "deletes a preset"); settings.removePersistentDomain(forName: suite)

let cols = 6, w = 347, h = 310, rows = (shots.count + cols - 1) / cols
let g = CGContext(data: nil, width: cols * w, height: rows * h, bitsPerComponent: 8, bytesPerRow: 0, space: CGColorSpace(name: CGColorSpace.sRGB)!, bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)!
g.setFillColor(CGColor(srgbRed: 0.55, green: 0.68, blue: 0.75, alpha: 1)); g.fill(CGRect(x: 0, y: 0, width: g.width, height: g.height))
NSGraphicsContext.current = NSGraphicsContext(cgContext: g, flipped: false)
for (i, s) in shots.enumerated() {
    let x = i % cols * w, y = (rows - 1 - i / cols) * h
    g.draw(s.1, in: CGRect(x: x, y: y, width: w, height: 287))
    (s.0 as NSString).draw(at: CGPoint(x: x + 8, y: y + h - 20), withAttributes: [.font: NSFont.boldSystemFont(ofSize: 13)])
}
try! NSBitmapImageRep(cgImage: g.makeImage()!).representation(using: .png, properties: [:])!.write(to: URL(fileURLWithPath: CommandLine.arguments[1]))
// Talk, pat and snore as fast as possible while the 3D view keeps drawing.
let end = Date().addingTimeInterval(4)
var lines = 0
while Date() < end {
    f.overlay.say("line \(lines)"); f.overlay.stars(at: CGPoint(x: 200, y: 300)); f.overlay.snoring(true, at: CGPoint(x: 200, y: 300), dt: 2)
    f.tick(1 / 60); lines += 1
    RunLoop.main.run(until: Date().addingTimeInterval(0.002))
}
need(lines > 100, "survives \(lines) quick changes while drawing")
print(failures == 0 ? "all passed" : "\(failures) failed"); exit(failures == 0 ? 0 : 1)
