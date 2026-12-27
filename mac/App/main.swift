import SwiftUI

final class App: NSObject, NSApplicationDelegate {
    private var floater: Floater!
    private var status: NSStatusItem!
    private var timer: Timer?
    private var last = CACurrentMediaTime()
    private let sizes: [(String, CGFloat)] = [("Small", 200), ("Medium", 280), ("Large", 380)]
    private let store = UserDefaults.standard
    private lazy var closet = Closet(store)
    private var customiser: NSWindow?

    func applicationDidFinishLaunching(_ note: Notification) {
        store.register(defaults: ["height": 280.0, "chatty": true])
        floater = Floater(height: store.double(forKey: "height"), style: closet.worn)
        floater.mascot.chatty = store.bool(forKey: "chatty")
        floater.mascot.borrow = { short in Dance.here.filter { !(short && $0.long) }.randomElement()?.load() }
        floater.view.makeMenu = { [unowned self] in menu() }
        status = NSStatusBar.system.statusItem(withLength: NSStatusItem.squareLength)
        status.button?.image = NSImage(systemSymbolName: "figure.wave", accessibilityDescription: "Desktop Mascot")
        status.menu = NSMenu(); status.menu!.delegate = self
        callOver()
        floater.tick(0.016)
        floater.panel.orderFrontRegardless()
        floater.mascot.say(floater.stage.style.nature.lines.hello)
        run(at: floater.rate)
        if CommandLine.arguments.contains("--customise") { customise() }
    }
    /// Move her once for each frame drawn, and change pace with what she is doing.
    private func run(at rate: Int) {
        timer?.invalidate()
        let t = Timer(timeInterval: 1 / Double(rate), repeats: true) { [unowned self] _ in
            let now = CACurrentMediaTime()
            floater.tick(Float(now - last)); last = now
            if floater.rate != rate { run(at: floater.rate) }
        }
        RunLoop.main.add(t, forMode: .common)
        timer = t
    }
    private func menu() -> NSMenu { let m = NSMenu(); fill(m); return m }
    private func fill(_ m: NSMenu) {
        m.removeAllItems()
        func item(_ title: String, _ action: Selector, tag: Int = 0, on: Bool = false) {
            let i = m.addItem(withTitle: title, action: action, keyEquivalent: ""); i.target = self; i.tag = tag; i.state = on ? .on : .off
        }
        item("Call Her Over", #selector(callOver))
        let cast = NSMenu(), who = m.addItem(withTitle: "Character", action: nil, keyEquivalent: "")
        for (i, p) in closet.all.enumerated() {
            if i == Closet.starters.count { cast.addItem(.separator()) }
            let entry = cast.addItem(withTitle: p.name, action: #selector(change), keyEquivalent: ""); entry.target = self; entry.tag = i
            entry.state = p.style == floater.stage.style ? .on : .off
        }
        who.submenu = cast
        item("Customise…", #selector(customise))
        if floater.mascot.mode == .routine { item("Stop Dancing", #selector(stopDance)) }
        let moves = NSMenu(), ask = m.addItem(withTitle: "Ask Her To", action: nil, keyEquivalent: "")
        for (i, move) in App.moves.enumerated() {
            let title = floater.mascot.seated && move.1 == (floater.mascot.onChair ? .chair : .sit) ? "Stand Up" : move.0
            let entry = moves.addItem(withTitle: title, action: #selector(askHer), keyEquivalent: ""); entry.target = self; entry.tag = i
        }
        let small = NSMenu(), more = moves.addItem(withTitle: "Little Habits", action: nil, keyEquivalent: ""); more.submenu = small
        for (i, h) in Habit.allCases.enumerated() { let entry = small.addItem(withTitle: h.label, action: #selector(askHabit), keyEquivalent: ""); entry.target = self; entry.tag = i }
        let dances = Dance.here
        if !dances.isEmpty { moves.addItem(.separator()) }
        for (i, d) in dances.enumerated() {
            let entry = moves.addItem(withTitle: "\(d.title) (\(d.credit))", action: #selector(dance), keyEquivalent: ""); entry.target = self; entry.tag = i
        }
        ask.submenu = moves
        item("Speech Bubbles", #selector(toggleChat), on: floater.mascot.chatty)
        m.addItem(.separator())
        for (i, s) in sizes.enumerated() { item(s.0, #selector(setSize), tag: i, on: floater.mascot.height == s.1) }
        m.addItem(.separator())
        let quit = m.addItem(withTitle: "Quit Desktop Mascot", action: #selector(NSApplication.terminate), keyEquivalent: ""); quit.target = NSApp
    }
    @objc private func callOver() {
        let p = NSEvent.mouseLocation, area = Floater.screenArea(p)
        floater.mascot.place(CGPoint(x: min(max(p.x, area.minX + 150), area.maxX - 150), y: area.minY + area.height * 0.35), falling: true)
    }
    private static let moves: [(String, Mode)] = [("Sit on a Chair", .chair), ("Sit on the Floor", .sit), ("Yawn", .yawn), ("Dance", .dance), ("Wave", .wave), ("Stretch", .stretch), ("Spin", .spin), ("Bow", .bow), ("Think", .think), ("Put Hands on Hips", .hips), ("Put Hands Behind Back", .behind), ("Do Her Own Pose", .own)]
    @objc private func change(_ i: NSMenuItem) {
        let all = closet.all
        guard i.tag < all.count else { return }
        floater.mascot.become(all[i.tag].style); closet.worn = all[i.tag].style; fitting?.style = all[i.tag].style
    }
    private var fitting: Fitting?
    @objc private func customise() {
        if customiser == nil {
            let f = Fitting(closet, style: floater.stage.style) { [unowned self] in
                guard $0 != floater.stage.style else { return }
                floater.mascot.wear($0); closet.worn = $0
            }
            let w = NSWindow(contentViewController: NSHostingController(rootView: CustomiseView(fitting: f)))
            w.title = "Customise"; w.styleMask = [.titled, .closable, .miniaturizable]; w.isReleasedWhenClosed = false; w.delegate = self; w.center()
            fitting = f; customiser = w
        }
        floater.mascot.posing = true
        NSApp.activate(); customiser!.makeKeyAndOrderFront(nil)
    }
    @objc private func askHer(_ i: NSMenuItem) { floater.mascot.ask(App.moves[i.tag].1) }
    @objc private func askHabit(_ i: NSMenuItem) { floater.mascot.ask(Habit.allCases[i.tag]) }
    @objc private func dance(_ i: NSMenuItem) {
        let dances = Dance.here
        if i.tag < dances.count, let r = dances[i.tag].load() { floater.mascot.perform(r) }
    }
    @objc private func stopDance() { floater.mascot.ask(.idle) }
    @objc private func toggleChat() { floater.mascot.chatty.toggle(); store.set(floater.mascot.chatty, forKey: "chatty") }
    @objc private func setSize(_ i: NSMenuItem) { floater.resize(sizes[i.tag].1); store.set(Double(sizes[i.tag].1), forKey: "height") }
}
extension App: NSWindowDelegate {
    func windowWillClose(_ n: Notification) { floater.mascot.posing = false; customiser = nil; fitting = nil }
}
extension App: NSMenuDelegate { func menuNeedsUpdate(_ m: NSMenu) { fill(m) } }

let app = NSApplication.shared
let delegate = App()
app.delegate = delegate
app.setActivationPolicy(.accessory)
app.run()
