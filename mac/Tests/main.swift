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
/// Draws every movement on one sheet, talks and snores as fast as possible while the 3D view keeps drawing, and reports.
func finish() -> Never {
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
}
if look.gender == .companion { testCompanion(); finish() }   // on joints of its own, so it has its own tests in companion.swift

m.place(CGPoint(x: -29300, y: -29600), falling: true)
run(0.15); need(m.mode == .fall, "drops in from above"); snap("fall")
run(1.0); need(m.mode == .idle && m.feet.y == floor.minY, "lands on the floor")
mouse = CGPoint(x: m.feet.x + 500, y: m.feet.y + 500); run(1); need(m.pose.headYaw > 0.2 && m.pose.headPitch < -0.1, "looks up at a pointer on the right"); snap("look right")
need(f.panel.ignoresMouseEvents, "clicks beside her pass through to other apps")
mouse = CGPoint(x: m.feet.x - 500, y: m.feet.y + 100); run(1); need(m.pose.headYaw < -0.2, "looks left"); snap("look left")
var grasp: Grasp?; f.onGrasp = { grasp = $0 }; run(0.1); need(grasp == nil, "the pointer stays as it is beside her")
mouse = CGPoint(x: m.feet.x, y: m.feet.y + 130); run(0.1); need(!f.panel.ignoresMouseEvents, "clicks on her reach her")
need(grasp == .open, "the pointer is an open hand over her")
let tall = CGFloat(look.style.height.scale)   // they are not all the same height
let start = m.feet.x
m.walk(to: start + 200); run(0.6); snap("walk 1"); run(0.3); snap("walk 2"); run(0.3); snap("walk 3")
need(m.mode == .walk && m.feet.x > start + 40 && m.pose.yaw > 1, "turns and walks right")
run(3); need(abs(m.feet.x - start - 200) < 1, "arrives where she was going")
m.walk(to: start); run(0.8); need(m.pose.yaw < -1, "turns and walks left"); snap("walk left"); run(3)
m.perform(.idle)
var leans: [Float] = []
for _ in 0..<40 { run(1); if m.mode != .idle { m.perform(.idle) }; leans.append(m.pose.tilt) }
// Zephyr stands planted on both feet and Sora barely moves, both on purpose.
if look == .zephyr { need(leans.max()! < 0.005 && leans.min()! > -0.005, "stands planted on both feet") } else {
    let least: Float = look == .sora ? 0.01 : 0.02; need(leans.max()! > least && leans.min()! < -least, "shifts weight from one leg to the other")
}
m.perform(.idle); run(1); do {
    let out = m.pose.armOut
    let (fine, what): (Bool, String) = switch look {
    case .mira: (out[0] < 0 && out[1] > 0.5, "stands with one hand on her hip")
    case .rei: (out.min() > 0.2, "stands with his hands at his pockets")
    case .kaelen: (out[0] > 0.2 && out[1] < 0, "stands with one hand at his pocket")
    case .zephyr: (out.min() > 0 && out.max() < 0.15, "stands with his arms a little out")
    default: (out.max() < 0, "arms hang loosely at the sides")
    }
    need(m.mode != .idle || fine, what)
}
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
for h in Habit.allCases where h.suits(.female) {
    m.perform(.idle); run(h.seated ? 0.3 : 0.8); m.ask(h); var waited: Float = 0
    while m.mode != .habit && waited < 6 { run(0.1); waited += 0.1 }
    let there = m.mode == .habit && m.habit == h && m.seated == h.seated; run(2.4); snap(h.label(look.gender))
    let b = f.stage.body, hands = b.hand.map { $0.simdWorldPosition / b.size }
    need(there && m.mode == .habit && hands.allSatisfy { $0.x.isFinite && $0.y > 0.2 && $0.y < 1.15 }, "habit: \(h.label(look.gender))")
    need(f.stage.body.phones.isHidden == (h != .listen), "headphones only for music: \(h.label(look.gender))")
    need(props.showing == [.phone, .can, .turn, .examine, .paper, .clock, .popcorn].filter { $0 == h }.count + (h.desk ? 1 : 0) + (h == .pen || h == .study ? 2 : 0), "holds only what she needs: \(h.label(look.gender))")
    if h.desk { need(hands.contains { $0.y > Props.top && $0.y < Props.top + 0.30 } && hands.allSatisfy { $0.y > Props.top }, "her hands stay above the desk: \(h.label(look.gender))") }
    run(h.length); need(m.mode != .habit || m.habit != h, "finishes: \(h.label(look.gender))")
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
// Joining in with what you are doing.
need(AppKind.of("com.spotify.client.helper") == .music && AppKind.of("com.google.Chrome.helper") == .browser && AppKind.of("com.apple.WebKit.GPU") == .browser && AppKind.of("us.zoom.xos") == .call && AppKind.of("com.microsoft.Powerpoint") == .slides, "knows common apps and their helpers")
need(AppKind.of("com.apple.logic10", category: "public.app-category.music") == .work && AppKind.of("x.y", category: "public.app-category.video") == .video && AppKind.of("com.google.ChromeX") == .other && AppKind.of("x.y") == .other, "goes by the category of others, and does not guess")
let song = Sight(sounding: [.music]), film = Sight(front: .browser, sounding: [.browser], awake: [.browser]), desk = Sight(front: .work), slides = Sight(front: .slides, awake: [.slides])
need(!Activity.watching.shows(in: Sight(front: .browser, sounding: [.browser])) && !Activity.watching.shows(in: Sight(front: .work, sounding: [.browser], awake: [.browser])) && !Activity.presenting.shows(in: Sight(front: .slides)) && !Activity.working.shows(in: Sight(front: .work, away: 400)), "sound in a tab, a film behind your work, open slides and an empty chair are not enough")
var mind = Attention(), tock = Date(timeIntervalSince1970: 1_800_000_000)
func pass(_ s: Sight, _ seconds: Int) { for _ in 0..<(seconds / 5) { tock += 5; mind.see(s, at: tock) } }
pass(film, 15); need(mind.first == nil, "waits before she believes it"); pass(film, 15); need(mind.first == .watching, "then sees you are watching something")
pass(Sight(), 10); pass(film, 5); need(mind.first == .watching, "a short pause changes nothing"); pass(Sight(), 30); need(mind.first == nil, "and she notices the end")
pass(desk, 150); need(mind.first == nil, "a glance at a document is not work"); pass(desk, 60); need(mind.first == .working, "three minutes are")
pass(Sight(front: .work, microphone: [.call]), 15); need(mind.first == .presenting, "a call comes before everything")
tock += 3600; mind.see(desk, at: tock); need(mind.first == nil, "starts afresh when the Mac was asleep")
var scene = song; m.now = { today }
func live(_ s: Sight, _ seconds: Int) { scene = s; for _ in 0..<(seconds * 4) { today += 0.25; run(0.25) } }
m.perform(.idle); run(1); f.overlay.say(""); m.sight = { scene }; let ears = f.stage.body.phones
live(song, 32); need(m.listening && !ears.isHidden && m.doing == .music, "puts on headphones when there is music"); snap("Music")
live(film, 60); need(m.doing == .watching && m.habit == .popcorn && m.mode == .habit && m.seated && ears.isHidden, "sits down with popcorn for a film"); snap("Film")
var still = true; for _ in 0..<45 { live(film, 1); if m.habit != .popcorn || !m.seated { still = false } }; need(still, "and stays for all of it")
f.overlay.say(""); live(slides, 14); need(m.doing == .presenting, "sees that you are presenting"); live(slides, 26)
need(m.mode == .sit && min(m.feet.x - floor.minX, floor.maxX - m.feet.x) < 0.3 * 280 && f.overlay.line.isEmpty, "goes and sits in a corner without a word"); snap("Slides")
click(); run(0.2); need(f.overlay.line.isEmpty, "says nothing even when poked"); m.count(300); need(!f.overlay.line.isEmpty, "but answers when you set a timer"); m.stopCounting(); live(slides, 40)
need(m.mode == .sit, "and goes back to her corner"); m.walk(to: spot); live(slides, 30); need(m.mode == .sit, "however often she is moved")
live(desk, 220); need(m.doing == .working && m.mode == .habit && m.habit.desk, "brings her desk when you work")
live(Sight(front: .work, sounding: [.music]), 40); need(m.listening && m.habit.desk && !ears.isHidden, "with headphones on if there is music"); snap("Work and music")
var free = false; for _ in 0..<1200 where !free { live(desk, 1); if m.resting > 0 && m.mode != .habit { free = true } }   // ten minutes at the desk, and the time between habits on top
need(free, "and takes a break from it")
f.view.mouseDown(with: event(.leftMouseDown)); m.sight = nil; f.view.mouseUp(with: event(.leftMouseUp)); need(m.doing == nil && !m.listening, "forgets it all when turned off"); run(3); need(ears.isHidden, "and takes the headphones off")
// Too much social media.
need(["https://x.com/home", "https://www.instagram.com/", "https://old.reddit.com/r/mac", "https://www.youtube.com/shorts/abc", "https://www.linkedin.com/feed/"].allSatisfy(Feed.isSocial), "knows social media by its address")
need(!["https://netflix.com/", "https://www.instagram.com/direct/inbox", "https://x.com/messages", "https://www.youtube.com/watch?v=1", "https://example.com/?u=https://x.com", "https://notreddit.com", "file:///x.com", ""].contains(where: Feed.isSocial), "and leaves messages, videos and other sites alone")
var tally = Scroll(), tick = today
func scrolling(_ on: Bool, _ seconds: Int, away: TimeInterval = 0) { for _ in 0..<(seconds / 5) { tick += 5; tally.see(Feed(on: on, away: away), at: tick) } }
scrolling(true, 1000); scrolling(false, 200); scrolling(true, 100); need(!tally.enough && tally.spent > 1050, "a short look elsewhere does not start the count again"); scrolling(true, 150); need(tally.enough, "twenty minutes is enough")
scrolling(false, 320); need(tally.spent == 0, "a real break does"); scrolling(true, 1500, away: 300); need(!tally.enough, "a page left open is not scrolling")
scrolling(true, 600); tick += 7200; tally.see(Feed(on: true), at: tick); need(tally.spent < 60, "nor is a night asleep")
var social = true; m.perform(.idle); run(1); f.overlay.say(""); m.feed = { Feed(on: social) }
for _ in 0..<1300 where !m.scolding { today += 1; run(0.25); if m.mode == .habit || m.mode == .routine { m.perform(.idle) } }
while m.scolding && m.mode != .sulk { run(0.1) }
for _ in 0..<60 { today += 5; run(0.25) }
need(m.mode == .sulk && !f.overlay.line.isEmpty, "turns her back on you after too much of it"); snap("Scrolling")
social = false; run(5.5); need(m.mode != .sulk && !m.scolding, "and forgives you when you stop"); m.feed = nil; run(2.5)

// Closing a window with its button: she runs over and presses it as well.
let shutting = Pane(id: 7, frame: CGRect(x: floor.minX + 300, y: floor.minY + 200, width: 600, height: 500)), corner = CGPoint(x: floor.minX + 316, y: floor.minY + 684)
need(Pane.pressed(corner, [shutting])?.id == 7 && Pane.pressed(CGPoint(x: corner.x + 200, y: corner.y), [shutting]) == nil && Pane.pressed(CGPoint(x: corner.x, y: corner.y - 100), [shutting]) == nil, "only the corner with the buttons counts")
need(Pane.pressed(corner, [Pane(id: 8, frame: shutting.frame.offsetBy(dx: -200, dy: 50)), shutting]) == nil, "and not under another window")
m.tricks = [.flip]; var touched = 0; let starry = m.onPoke; m.onPoke = { touched += 1; starry() }
func bonesNow() -> Body { f.stage.body }
func poked(_ spot: CGPoint, from x: CGFloat) -> Float {
    m.place(CGPoint(x: x, y: floor.minY), falling: false); run(0.6); m.shut(at: spot); let was = touched
    for _ in 0..<600 where touched == was { run(1.01 / 60) }
    run(4.01 / 60); guard let a = m.aim, touched > was else { return 999 }
    let b = f.stage.body, i = a.facing > 0 ? 0 : 1, h = b.hand[i].simdWorldPosition, tip = h + simd_normalize(h - b.foreArm[i].simdWorldPosition) * 0.08 * b.size
    return hypot(Float(m.feet.x - spot.x) + tip.x * 280, Float(m.feet.y - spot.y) + tip.y * 280)
}
m.shut(at: corner); need(m.mode != .dash, "stays where she is unless she is to join in"); m.sight = { Sight() }
mouse = CGPoint(x: floor.minX + 1300, y: floor.minY + 60)
m.place(CGPoint(x: floor.minX + 1000, y: floor.minY), falling: false); run(0.6); m.shut(at: corner, minimise: shutting.minimises(corner)); run(0.25); need(m.mode == .dash && m.pose.yaw < -0.9, "runs to where the button was"); snap("Run over")
let ghost = f.ghost; need(ghost.spot == corner && ghost.panel.isVisible && ghost.panel.ignoresMouseEvents && abs(ghost.panel.frame.midX - corner.x) < 1 && abs(ghost.panel.frame.midY - corner.y) < 1, "a button waits there for her")
need(m.aim?.minimise == false && shutting.minimises(CGPoint(x: corner.x + 20, y: corner.y)), "a red one to close, a yellow one to minimise")
m.perform(.idle); run(0.1); need(ghost.spot == nil, "and goes when she is stopped on her way")
need(poked(corner, from: floor.minX + 1000) < 14, "jumps and touches it with her finger"); need(ghost.spot == nil, "which pops the button"); snap("Press"); run(2.5); need(m.feet.y == floor.minY && m.mode != .poke, "and lands again")
var kicks = 0, turned: [Float] = [], hops: [CGFloat] = []; let puff = m.onKick; m.onKick = { kicks += 1; puff() }
m.place(CGPoint(x: floor.minX + 1000, y: floor.minY), falling: false); run(0.6); m.shut(at: corner)
for _ in 0..<600 where !(m.mode == .poke && m.time > 0.92 * (m.aim?.touch ?? 9)) { let y = m.feet.y; run(1.01 / 60); hops.append(abs(m.feet.y - y)); turned.append(m.flip); if turned.last! > 2.8 && turned[max(0, turned.count - 2)] <= 2.8 { snap("Flip") } }
need(kicks == 1 && turned.contains { $0 > 2.5 && $0 < 3.8 } && zip(turned, turned.dropFirst()).allSatisfy { $1 >= $0 }, "kicks off halfway up and goes right round on the way to a high one")
need(hops.max()! < 45 && abs(m.flip - 2 * .pi) < 0.01, "in one movement, and is upright to press it"); m.onKick = puff; run(3)
need(poked(CGPoint(x: floor.minX + 700, y: floor.minY + 230), from: floor.minX + 300) < 14 && m.feet.y == floor.minY, "a low one she reaches standing"); snap("Press low"); run(1.5); need(m.mode != .poke, "and is done with it")
need(poked(CGPoint(x: floor.minX + 14, y: floor.maxY - 14), from: floor.minX + 700) < 14, "reaches the very corner of the screen"); run(3)
m.ask(.chair); run(2.5); m.shut(at: corner); run(0.3); let rising = m.feet.x; need(m.mode == .dash, "gets up from her chair for it"); run(1.2); need(m.feet.x != rising && chair.isHidden, "and leaves it behind"); run(6)
// Other ways to get there.
do {
    let low = CGPoint(x: floor.minX + 700, y: floor.minY + 330), stunts = f.stunts
    m.tricks = [.slide]; m.lastTrick = nil
    m.place(CGPoint(x: floor.minX + 100, y: floor.minY), falling: false); run(0.6); m.shut(at: low); var down: CGFloat = 0
    for _ in 0..<300 where m.mode != .poke { run(1.01 / 60) }; let from = m.feet.x; run(0.18); snap("Slide"); down = CGFloat(bonesNow().hips.simdWorldPosition.y); need(m.feet.x > from + 100 && m.feet.y == floor.minY && down < 0.40, "slides along the floor"); run(3)
    need(poked(low, from: floor.minX + 100) < 14 && m.aim?.trick == .slide, "and comes up out of it to press"); run(2.5)
    m.tricks = [.stairs]; need(poked(corner, from: floor.minX + 1200) < 14 && m.aim?.trick == .stairs && stunts.stairs.isVisible, "hops up steps to a high one"); snap("Stairs")
    need(m.aim.map { a in a.steps.count >= 4 && a.steps.allSatisfy { stunts.stairs.frame.contains($0) } && abs(a.steps.last!.y - m.feet.y) < 1 } ?? false, "which are where her feet go"); run(2.5); need(!stunts.stairs.isVisible && m.feet.y == floor.minY, "and go away again")
    m.tricks = [.ball]; m.place(CGPoint(x: floor.minX + 800, y: floor.minY), falling: false); run(0.6); m.shut(at: corner); run(0.15); need(m.mode == .poke && stunts.ball.isVisible, "throws a ball from where she is"); snap("Throw")
    let hit = touched; var nearest: CGFloat = 999, leap: CGFloat = 0, last: CGPoint?
    for _ in 0..<200 where touched == hit { run(1.01 / 60); if let b = m.ball { nearest = min(nearest, hypot(b.at.x - corner.x, b.at.y - corner.y)); if let l = last { leap = max(leap, hypot(b.at.x - l.x, b.at.y - l.y)) }; last = b.at } }
    need(touched > hit && nearest < 25 && leap < 60 && m.feet.y == floor.minY, "and it flies to the button"); run(2); need(!stunts.ball.isVisible && m.ball == nil, "and is gone afterwards")
    need(Poke(.stairs, low.applying(.init(translationX: 0, y: -100)), from: CGPoint(x: floor.minX + 100, y: floor.minY), arm: f.stage.being.arm, height: 280, area: floor) == nil && Poke(.slide, corner, from: CGPoint(x: floor.minX + 1000, y: floor.minY), arm: f.stage.being.arm, height: 280, area: floor) == nil, "no steps for a low button, no slide for a high one")
    // Through a portal: in beside her, out by the button, and only the part on this side of it shows.
    m.tricks = [.portal]; m.place(CGPoint(x: floor.minX + 1000, y: floor.minY), falling: false); run(0.6); m.shut(at: corner); let whole = f.cut.frame.width; run(0.2); snap("Portal in")
    need(m.mode == .poke && stunts.gates[0].isVisible && f.cut.frame.width < whole * 0.7 && m.feet.x < floor.minX + 1000, "runs into a portal, and is cut off where she enters")
    run(0.12); need(stunts.gates[1].isVisible && abs(m.feet.x - corner.x) < 400, "and is by the button at once"); need(poked(corner, from: floor.minX + 1000) < 14 && m.aim?.trick == .portal, "pressing it as she comes out"); snap("Portal out"); need(f.cut.frame.width == whole, "all of her")
    run(2.5); need(!stunts.gates.contains { $0.isVisible } && m.feet.y == floor.minY, "and the portals close")
    // Over the windows that lie on the way.
    let town = [Pane(id: 21, frame: CGRect(x: floor.minX + 900, y: floor.minY + 60, width: 420, height: 260)), Pane(id: 22, frame: CGRect(x: floor.minX + 480, y: floor.minY + 150, width: 400, height: 380))]
    m.panes = { _ in town }; m.tricks = [.windows]; m.place(CGPoint(x: floor.minX + 1300, y: floor.minY), falling: false); run(0.6); m.shut(at: corner)
    let way = m.aim?.legs ?? []; need(m.aim?.trick == .windows && way.count == 3 && zip(way, town).allSatisfy { abs($0.to.y - $1.frame.maxY) < 1 && $1.frame.minX < $0.to.x && $0.to.x < $1.frame.maxX }, "jumps from window to window")
    var jerk: CGFloat = 0, on = 0; for _ in 0..<300 where m.mode != .poke { run(1.01 / 60) }
    for _ in 0..<200 where m.mode == .poke && m.time < m.aim!.touch { let p = m.feet; run(1.01 / 60); jerk = max(jerk, hypot(m.feet.x - p.x, m.feet.y - p.y)); if town.contains(where: { abs($0.frame.maxY - m.feet.y) < 1 }) { on += 1; if on == 1 { snap("Window hop") } } }
    need(jerk < 60 && on >= 4, "landing on each edge"); run(3); need(poked(corner, from: floor.minX + 1300) < 14 && m.aim?.trick == .windows, "and reaching the button from the last"); run(3); need(m.feet.y == floor.minY, "and comes down")
    m.panes = { _ in [] }; m.place(CGPoint(x: floor.minX + 1300, y: floor.minY), falling: false); run(0.3); m.shut(at: corner); need(m.aim?.trick == .flip, "with no windows she finds another way"); m.perform(.idle); run(2)
    // From up on a window she goes straight on.
    for (t, name) in [(Poke.Trick.windows, "over the next"), (.portal, "through a portal")] {
        m.panes = { _ in [town[0]] }; m.place(CGPoint(x: floor.minX + 1150, y: floor.minY), falling: false); run(0.6); _ = m.climb(); until(.ledge); run(2); m.panes = { _ in town }
        need(m.mode == .ledge, "sits on a window"); m.tricks = [t]; let high = m.feet.y; m.shut(at: corner); run(0.05); need(m.mode == .poke && abs(m.feet.y - high) < 40 && chair.isHidden, "and sets off from there, \(name)"); let was = touched; for _ in 0..<120 where touched == was { run(1.01 / 60) }; need(touched > was && chair.isHidden, "to the button"); run(3); m.perform(.idle)
    }
    m.panes = nil; m.sight = { Sight() }
    // Quick, however far it is.
    var slowest: Float = 0; for t in Poke.Trick.allCases { m.tricks = [t]; m.place(CGPoint(x: floor.minX + 1340, y: floor.minY), falling: false); run(0.6); m.shut(at: corner); let was = touched; var took: Float = 0; while touched == was && took < 5 { run(1.01 / 60); took += 1 / 60 }; print("      \(m.aim!.trick) \(took) s"); slowest = max(slowest, took); run(3) }
    need(slowest < 1.6, "is there within \(slowest) s, whichever way")
    m.tricks = Poke.Trick.allCases; var seen: [Poke.Trick] = []
    for _ in 0..<24 { m.place(CGPoint(x: floor.minX + 1000, y: floor.minY), falling: false); m.shut(at: corner); seen.append(m.aim!.trick) }
    need(Set(seen).count == 4 && zip(seen, seen.dropFirst()).allSatisfy { $0 != $1 }, "never the same way twice running"); m.tricks = [.flip]; m.perform(.idle); run(1)
}
// Setting off as the pointer comes near, before the click.
need(Pane.near(CGPoint(x: corner.x - 40, y: corner.y + 30), [shutting])?.id == 7 && Pane.near(CGPoint(x: corner.x + 150, y: corner.y), [shutting]) == nil && Pane.near(corner, [Pane(id: 8, frame: shutting.frame.offsetBy(dx: -200, dy: 50)), shutting]) == nil, "sees the pointer near the buttons, but not under another window")
func early() { m.eager = nil; m.place(CGPoint(x: floor.minX + 1000, y: floor.minY), falling: false); run(0.6); m.shut(at: corner, early: true) }
let clicked = CGPoint(x: corner.x + 8, y: corner.y - 6)
early(); run(0.2); need(m.mode == .dash && ghost.spot == nil, "sets off with no button left behind yet"); m.shut(at: clicked); run(0.05); need(m.mode == .dash && ghost.spot == clicked, "a click on the way joins in"); run(4)
early(); for _ in 0..<200 where m.mode != .poke { run(1.01 / 60) }; let trip = m.time; run(0.1); m.shut(at: clicked); run(0.05); need(m.mode == .poke && m.time > trip && ghost.spot == corner, "even in the air"); run(3); need(ghost.spot == nil, "and the button is popped")
early(); touched = 0; for _ in 0..<200 where touched == 0 { run(1.01 / 60) }; run(2); m.shut(at: clicked); need(m.mode != .dash && touched == 1, "does not come back for one she pressed before you"); m.shut(at: clicked); need(m.mode == .dash, "but does for the next window"); run(4)
m.focus(); run(4); m.shut(at: corner); need(m.mode != .dash, "but does not leave your focus session"); m.stopCounting(); run(2); m.perform(.idle); m.sight = nil; m.onPoke = starry; m.tricks = Poke.Trick.allCases; run(1.5)

// Windows to climb. Two of them, the front one over part of the other's edge.
let wide = Pane(id: 1, frame: CGRect(x: floor.minX + 100, y: floor.minY + 100, width: 1200, height: 420)), front = Pane(id: 2, frame: CGRect(x: floor.minX + 500, y: floor.minY + 200, width: 400, height: 500))
let seen = Ledge.all([front, wide], in: floor, side: 40)
need(seen.count == 2 && seen[1].spans.count == 2 && !seen[1].holds(floor.minX + 700) && seen[1].holds(floor.minX + 300) && seen[0].holds(floor.minX + 700), "only the part of an edge that shows is for sitting")
need(!seen[1].holds(floor.minX + 150), "keeps clear of the close button")
need(Ledge.all([Pane(id: 3, frame: floor), Pane(id: 4, frame: CGRect(x: floor.minX, y: floor.minY, width: 100, height: 300))], in: floor, side: 40).isEmpty, "not on full screen or tiny windows")
var house = [wide]; m.perform(.idle); run(1.5); m.panes = { _ in house }
func until(_ mode: Mode, _ most: Int = 400) { for _ in 0..<most where m.mode != mode { run(0.05) } }
let bones = f.stage.body
need(m.climb(), "finds a window"); until(.hang); need(m.mode == .hang, "jumps up and hangs from it"); run(0.8)
need(abs(CGFloat(bones.hand[0].simdWorldPosition.y) * 280 + m.feet.y - wide.frame.maxY) < 25, "her hands are on its edge"); snap("Hang")
// All the way up her hands stay where they took hold, and then her hips settle on the edge without a jump. The little give in her grip grows with her height.
var slip: [SIMD2<Float>] = [], hipRise: [Float] = []
func edgeUp(_ n: SCNNode) -> Float { n.simdWorldPosition.y * 280 + Float(m.feet.y - wide.frame.maxY) }
while m.mode == .hang { slip.append(SIMD2(bones.hand[0].simdWorldPosition.x, bones.hand[1].simdWorldPosition.x) * 280); hipRise.append(edgeUp(bones.hips)); if abs(edgeUp(bones.hand[0])) > 16.5 || abs(edgeUp(bones.hand[1])) > 16.5 { slip.append(SIMD2(999, 999)) }; run(1.01 / 60) }
need((0..<2).allSatisfy { i in slip.map { $0[i] }.max()! - slip.map { $0[i] }.min()! < 8 * bones.style.height.scale }, "her hands do not slide or let go as she pulls herself up")
for _ in 0..<90 { hipRise.append(edgeUp(bones.hips)); run(1.01 / 60) }
need(zip(hipRise, hipRise.dropFirst()).allSatisfy { abs($1 - $0) < 9 } && hipRise.max()! < 40, "goes from hanging to sitting in one movement")
until(.ledge); run(2.5); need(m.mode == .ledge && m.seated && chair.isHidden && abs(m.feet.y + m.rest - wide.frame.maxY) < 2, "sits down on the edge without a chair"); snap("Ledge")
var knees: [Float] = [], high: [Float] = []; for _ in 0..<80 { run(0.05); knees.append(m.pose.knee[0]); high.append(bones.hips.simdWorldPosition.y) }
need(knees.max()! - knees.min()! > 0.3 && high.max()! - high.min()! < 0.012, "swings her legs and nothing else")
let where_ = m.feet; house = [Pane(id: 1, frame: wide.frame.offsetBy(dx: 60, dy: -50))]; run(0.2)
need(abs(m.feet.x - where_.x - 60) < 1 && abs(m.feet.y - where_.y + 50) < 2 && m.mode == .ledge, "rides along when it moves")
let laugh = m.pats; mouse = CGPoint(x: m.feet.x, y: m.feet.y + m.brow * 280 - m.sunk * 280)
for i in 0..<40 { mouse.x = m.feet.x + (i % 8 < 4 ? -22 : 22); run(0.04) }
need(m.pats > laugh && m.mode == .ledge, "can be patted up there"); mouse.x = m.feet.x; run(0.1)
click(); run(0.1); need(m.mode == .fall, "hops when poked"); until(.ledge, 60); need(m.mode == .ledge, "and lands on it again"); mouse.x += 400; run(1.5)
m.ask(.bow); until(.bow, 100); need(m.mode == .bow && m.feet.y == floor.minY, "comes down first when asked for something else"); run(3)
m.panes = nil; m.perform(.idle); run(1); m.panes = { _ in house }
_ = m.climb(); until(.ledge); run(1.5); house = [front, house[0]].map { Pane(id: $0.id, frame: $0.id == 2 ? CGRect(x: m.feet.x - 200, y: floor.minY + 200, width: 400, height: 500) : $0.frame) }; run(0.1)
need(m.mode == .fall, "falls when another window covers her place"); run(1.5); house = [wide]
_ = m.climb(); until(.ledge); run(1); house = []; run(0.1); need(m.mode == .fall, "or when it is closed"); run(1.5); need(m.feet.y == floor.minY, "back to the floor")
house = [Pane(id: 5, frame: CGRect(x: floor.minX + 100, y: floor.minY + 100, width: 1200, height: 770))]
need(m.climb(), "a window without room above it will do"); until(.hang); var top = m.feet.y, low = m.feet.y; for _ in 0..<120 where m.mode == .hang { run(0.05); if m.mode == .hang { top = max(top, m.feet.y); low = min(low, m.feet.y) } }
need(top - low > 10 && m.mode != .ledge, "for a pull-up"); run(3); need(m.feet.y == floor.minY, "and she drops down again")
house = [wide]; m.perform(.idle); run(0.5); mouse = CGPoint(x: m.feet.x, y: m.feet.y + 0.9 * tall * 280); f.view.mouseDown(with: event(.leftMouseDown))
for _ in 0..<30 { mouse.x += (floor.midX - mouse.x) * 0.2; mouse.y += (wide.frame.maxY + 260 - mouse.y) * 0.2; f.view.mouseDragged(with: event(.leftMouseDragged)); run(0.05) }
need(grasp == .closed, "the hand closes while it carries her")
f.view.mouseUp(with: event(.leftMouseUp)); until(.ledge, 60); need(m.mode == .ledge, "sits where you drop her"); mouse.x += 400; run(1)
m.sight = { slides }; for _ in 0..<60 { today += 0.5; run(0.5) }; need(m.mode == .sit && m.feet.y == floor.minY, "comes down when you present"); m.sight = nil
_ = { m.perform(.idle); run(1.5); m.climb(); until(.ledge); run(1) }(); m.panes = nil; need(m.mode == .fall, "comes down when it is turned off"); run(2)
house = []; m.panes = { _ in house }; f.overlay.say(""); m.askUp(); run(2); need(m.mode != .leap && !f.overlay.line.isEmpty, "says so when there is nothing to climb"); m.panes = nil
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
for next in others { m.become(next); run(1.5); if f.stage.style != next.style || f.stage.scene.rootNode.childNodes.filter({ $0 === f.stage.being.root }).count != 1 || m.feet != place { changed = false } }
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
need(odd, "surprise looks all work")
need((0..<40).allSatisfy { _ in let s = Style.surprise(.male); return s.gender == .male && s.nature.gender == .male && s.bottom != .skirt }, "a surprise for a man is still a man")
m.wear(look.style); run(0.5); need(Habit.little.filter { $0.suits(.female) && !m.habits.contains($0) } == (look.gender == .male ? [.twirl, .nails] : []), "men leave out twirling hair and checking nails")
// Settings are kept, and the login switch always shows what macOS says.
do {
    struct No: Error {}
    let own = "desktop-mascot-settings-\(look.rawValue)", d = UserDefaults(suiteName: own)!; d.removePersistentDomain(forName: own)
    var on = false, refuse = false, changes = 0
    let login = Preferences.Login(isOn: { on }, set: { if refuse { throw No() }; on = $0 }, waiting: { false })
    let p = Preferences(d, login: login); p.changed = { changes += 1 }
    need(p.height == 280 && p.chatty && p.notices && !p.activities && !p.nudges && p.climbs && p.focus == 25 && p.rest == 5 && p.chime && !p.login && p.isNew, "settings start as before")
    p.height = 380; p.chatty = false; p.notices = false; p.activities = true; p.nudges = true; p.climbs = false; p.focus = 45; p.rest = 10; p.chime = false; p.welcomed()
    let q = Preferences(d, login: login)
    need(changes == 9 && q.height == 380 && !q.chatty && !q.notices && q.activities && q.nudges && !q.climbs && q.focus == 45 && q.rest == 10 && !q.chime && !q.isNew, "settings are there next time")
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
let shareOfHair = Look.people.firstIndex(of: look)!
for (i, tie) in Tied.allCases.enumerated() where i % Look.people.count == shareOfHair {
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
need(older("bob")?.gender == .female, "opens presets saved before there were men")
need(older("original")?.tufts == true && older("bob")?.tufts == false, "older presets keep or lack the double cowlick as before")
// Every garment builds and shows. The test runs share them out.
let share = Look.people.firstIndex(of: Look(rawValue: CommandLine.arguments.count > 2 ? CommandLine.arguments[2] : "original") ?? .original)!
for (i, t) in Top.allCases.enumerated() where i % Look.people.count == share {
    for (k, b) in Bottom.allCases.enumerated() {
        var s = Look.people[(i * 4 + k) % Look.people.count].style; s.top = t; s.bottom = b; s.topPattern = Pattern.allCases[(i + k) % Pattern.allCases.count]; s.bottomPattern = Pattern.allCases[(i + 2 * k) % Pattern.allCases.count]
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

finish()
