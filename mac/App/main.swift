import ServiceManagement
import SwiftUI

final class App: NSObject, NSApplicationDelegate {
    private var floater: Floater!
    private var status: NSStatusItem!
    private var timer: Timer?
    private let lookout = Lookout(), sites = SiteReader(), spotter = Spotter()
    private lazy var buttons = ButtonWatch(near: { [unowned self] in floater.mascot.shut(at: $0, minimise: $1, early: true) }, pressed: { [unowned self] in floater.mascot.shut(at: $0, minimise: $1) })
    private var last = CACurrentMediaTime()
    private let store = UserDefaults.standard
    private lazy var closet = Closet(store)
    private lazy var preferences = Preferences(store, login: .init(isOn: { [.enabled, .requiresApproval].contains(SMAppService.mainApp.status) },
        set: { if $0 { try SMAppService.mainApp.register() } else { try SMAppService.mainApp.unregister() } }, waiting: { SMAppService.mainApp.status == .requiresApproval }))
    private var customiser: NSWindow?, settings: NSWindow?, greeter: NSWindow?, present: Present?

    func applicationDidFinishLaunching(_ note: Notification) {
        floater = Floater(height: preferences.height, style: closet.worn)
        preferences.changed = { [unowned self] in follow() }; follow()
        floater.mascot.borrow = { short in Dance.here.filter { !(short && $0.long) }.randomElement()?.load() }
        floater.mascot.onRing = { [unowned self] in floater.ring(); if preferences.chime && !floater.mascot.hushed { NSSound(named: "Glass")?.play() } }
        floater.view.makeMenu = { [unowned self] in menu() }
        status = NSStatusBar.system.statusItem(withLength: NSStatusItem.squareLength)
        let icon = Bundle.main.image(forResource: "MenuIcon") ?? NSImage(systemSymbolName: "figure.wave", accessibilityDescription: nil)
        icon?.isTemplate = true; icon?.accessibilityDescription = "openwaifu"   // a template follows light and dark menu bars
        status.button?.image = icon
        status.menu = NSMenu(); status.menu!.delegate = self
        if preferences.isNew { welcome() } else { arrive() }
        if CommandLine.arguments.contains("--customise") { customise() }
        if CommandLine.arguments.contains("--settings") { showSettings() }
        if CommandLine.arguments.contains("--welcome") { welcome() }
    }
    private var handShown = false
    /// macOS lets only the app in front change the pointer, and she never is. This asks for an exception. Apple has not documented it,
    /// so it is looked up while running: if it ever goes away, the pointer just stays an arrow.
    private func allowHand() {
        typealias Connection = @convention(c) () -> Int32
        typealias SetProperty = @convention(c) (Int32, Int32, CFString, CFTypeRef) -> Int32
        let loaded = UnsafeMutableRawPointer(bitPattern: -2) // RTLD_DEFAULT
        guard let connection = dlsym(loaded, "CGSMainConnectionID"), let set = dlsym(loaded, "CGSSetConnectionProperty") else { return }
        let id = unsafeBitCast(connection, to: Connection.self)()
        _ = unsafeBitCast(set, to: SetProperty.self)(id, id, "SetsCursorInBackground" as CFString, kCFBooleanTrue)
    }
    /// The pointer is a hand over her. Only where nothing covers her, such as her own menu.
    private func show(_ g: Grasp?) {
        let mine = g == .closed || (g != nil && NSWindow.windowNumber(at: NSEvent.mouseLocation, belowWindowWithWindowNumber: 0) == floater.panel.windowNumber)
        if mine { (g == .closed ? NSCursor.closedHand : .openHand).set() } else if handShown { NSCursor.arrow.set() }
        handShown = mine
    }
    /// She comes onto the desktop. A new user has chosen her first.
    private func arrive() {
        guard timer == nil else { return }
        allowHand()
        floater.onGrasp = { [unowned self] in show($0) }
        callOver()
        floater.tick(0.016)
        floater.panel.orderFrontRegardless()
        floater.mascot.say(floater.stage.style.nature.lines.hello)
        run(at: floater.rate)
    }
    /// Do as the settings say.
    private func follow() {
        let m = floater.mascot
        if m.height != preferences.height { floater.resize(preferences.height) }
        m.chatty = preferences.chatty; m.senses = preferences.notices ? Senses.read : nil; m.sight = preferences.activities ? lookout.glance : nil
        buttons.on = preferences.activities
        if preferences.nudges != (m.feed != nil) { sites.reset(); m.feed = preferences.nudges ? sites.glance : nil }
        if preferences.climbs != (m.panes != nil) { m.panes = preferences.climbs ? spotter.glance : nil }
        m.focusLength = Double(preferences.focus) * 60; m.restLength = Double(preferences.rest) * 60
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
        let words = floater.stage.style.gender
        item("Call \(words.Them) Over", #selector(callOver))
        let cast = NSMenu(), who = m.addItem(withTitle: "Character", action: nil, keyEquivalent: "")
        for (i, p) in closet.all.enumerated() {
            if i == 0 { cast.addItem(.sectionHeader(title: "Female")) }
            if i == Look.allCases.firstIndex(where: { $0.gender == .male }) { cast.addItem(.sectionHeader(title: "Male")) }
            if i == Look.allCases.firstIndex(where: { $0.gender == .companion }) { cast.addItem(.sectionHeader(title: "Companion")) }
            if i == Look.allCases.count { cast.addItem(.sectionHeader(title: "Outfits")) }
            if i == Closet.starters.count { cast.addItem(.sectionHeader(title: "Your Presets")) }
            let entry = cast.addItem(withTitle: p.name, action: #selector(pickCharacter), keyEquivalent: ""); entry.target = self; entry.tag = i
            entry.state = p.style == floater.stage.style ? .on : .off
        }
        who.submenu = cast
        item("Customise…", #selector(customise)); item("Settings…", #selector(showSettings))
        if floater.mascot.mode == .routine { item("Stop Dancing", #selector(stopDance)) }
        let moves = NSMenu(), ask = m.addItem(withTitle: "Ask \(words.Them) To", action: nil, keyEquivalent: "")
        for (i, move) in App.moves.enumerated() where words.does(move.1) {
            let title = floater.mascot.seated && move.1 == (floater.mascot.onChair ? .chair : .sit) ? "Stand Up" : words == .companion && move.1 == .chair ? "Sit on a Stump" : words == .companion && move.1 == .own ? "Give a Hug" : move.1 == .own ? "Do \(words.Their) Own Pose" : move.0
            let entry = moves.addItem(withTitle: title, action: #selector(askHer), keyEquivalent: ""); entry.target = self; entry.tag = i
        }
        if preferences.climbs { let up = moves.addItem(withTitle: floater.mascot.aloft ? "Come Down" : "Climb a Window", action: #selector(climb), keyEquivalent: ""); up.target = self }
        let small = NSMenu(), more = moves.addItem(withTitle: "Little Habits", action: nil, keyEquivalent: ""); more.submenu = small
        for (i, h) in Habit.allCases.enumerated() where h.suits(words) { let entry = small.addItem(withTitle: h.label(words), action: #selector(askHabit), keyEquivalent: ""); entry.target = self; entry.tag = i }
        let dances = words == .companion ? [] : Dance.here   // made for people
        if !dances.isEmpty { moves.addItem(.separator()) }
        for (i, d) in dances.enumerated() {
            let entry = moves.addItem(withTitle: "\(d.title) (\(d.credit))", action: #selector(dance), keyEquivalent: ""); entry.target = self; entry.tag = i
        }
        ask.submenu = moves
        let clock = NSMenu(), time = m.addItem(withTitle: "Timer", action: nil, keyEquivalent: ""); time.submenu = clock
        func choice(_ title: String, _ action: Selector?, tag: Int = 0) { let i = clock.addItem(withTitle: title, action: action, keyEquivalent: ""); i.target = self; i.tag = tag }
        if let c = floater.mascot.countdown {
            time.title = c.kind == .timer ? "Timer" : "Focus Sessions"
            choice("\(c.kind == .timer ? "Timer" : c.kind == .focus ? "Focus" : "Break"): \(Countdown.words(c.left(Date()))) left", nil)
            choice(c.kind == .timer ? "Stop Timer" : "Stop Focus Sessions", #selector(stopCounting)); clock.addItem(.separator())
        }
        for n in [5, 15, 25] { choice("\(n) Minutes", #selector(startTimer), tag: n) }
        choice("Other…", #selector(otherTimer)); clock.addItem(.separator())
        choice("Focus Sessions (\(preferences.focus) Minutes, Then a \(preferences.rest) Minute Break)", #selector(focus))
        item("Notice My Day", #selector(toggleNotices), on: preferences.notices)
        item("Join In with What I'm Doing", #selector(toggleActivities), on: preferences.activities)
        item("Nudge Me Off Social Media", #selector(toggleNudges), on: preferences.nudges)
        item("Climb on Windows", #selector(toggleClimbs), on: preferences.climbs)
        item("Speech Bubbles", #selector(toggleChat), on: preferences.chatty)
        m.addItem(.separator())
        for (i, s) in Preferences.sizes.enumerated() { item(s.name, #selector(setSize), tag: i, on: preferences.height == s.height) }
        m.addItem(.separator())
        let quit = m.addItem(withTitle: "Quit openwaifu", action: #selector(NSApplication.terminate), keyEquivalent: ""); quit.target = NSApp
    }
    @objc private func callOver() {
        let p = NSEvent.mouseLocation, area = Floater.screenArea(p)
        floater.mascot.place(CGPoint(x: min(max(p.x, area.minX + 150), area.maxX - 150), y: area.minY + area.height * 0.35), falling: true)
    }
    private static let moves: [(String, Mode)] = [("Sit on a Chair", .chair), ("Sit on the Floor", .sit), ("Yawn", .yawn), ("Dance", .dance), ("Wave", .wave), ("Stretch", .stretch), ("Spin", .spin), ("Bow", .bow), ("Think", .think), ("Put Hands on Hips", .hips), ("Put Hands Behind Back", .behind), ("Do Her Own Pose", .own)]
    @objc private func pickCharacter(_ i: NSMenuItem) {
        let all = closet.all
        guard i.tag < all.count else { return }
        change(to: all[i.tag].style)
    }
    private func change(to style: Style) {
        guard style != floater.stage.style else { return }
        floater.mascot.become(style); closet.worn = style; fitting?.style = style; present?.style = style
    }
    private func window(_ title: String, _ view: some View, edgeToEdge: Bool = false) -> NSWindow {
        let c = NSHostingController(rootView: view); if edgeToEdge { c.safeAreaRegions = [] }
        let w = NSWindow(contentViewController: c)
        w.title = title; w.isReleasedWhenClosed = false; w.delegate = self
        return w
    }
    /// A window drawn right up to its top edge.
    private func bare(_ title: String, _ size: NSSize, _ view: some View) -> NSWindow {
        let w = window(title, view, edgeToEdge: true)
        w.styleMask = [.titled, .closable, .fullSizeContentView]; w.titlebarAppearsTransparent = true; w.titleVisibility = .hidden
        w.setContentSize(size); w.center()
        return w
    }
    @objc private func showSettings() {
        preferences.refresh()
        if settings == nil {
            let p = Present(floater.stage.style, closet.all); present = p
            let tall = min(900, (NSScreen.main?.visibleFrame.height ?? 900) - 20)
            settings = bare("Settings", NSSize(width: 780, height: tall), SettingsView(preferences: preferences, her: p, height: tall, wear: { [unowned self] in change(to: $0) }, customise: { [unowned self] in customise() }, welcome: { [unowned self] in welcome() }))
        }
        NSApp.activate(); settings!.makeKeyAndOrderFront(nil)
    }
    private func welcome() {
        preferences.refresh()
        if greeter == nil {
            let before = floater.stage.style   // so choosing the one who is already here keeps her outfit
            greeter = bare("Welcome", NSSize(width: 920, height: 660), WelcomeView(preferences: preferences, who: before.nature, bring: { [unowned self] look in
                let style = look == before.nature ? before : look.style
                if timer == nil { floater.mascot.wear(style); closet.worn = style; present?.style = style } else { change(to: style) }
                preferences.welcomed(); arrive(); standBeside()
            }, done: { [unowned self] in greeter?.close() }))
        }
        NSApp.activate(); greeter!.makeKeyAndOrderFront(nil)
    }
    /// Next to the welcome window where there is room, not in front of its words.
    private func standBeside() {
        guard let w = greeter, let area = w.screen?.visibleFrame else { return }
        let reach = CGFloat(preferences.height) * 0.35, left = w.frame.minX - reach, right = w.frame.maxX + reach
        let x = left > area.minX + reach ? left : right < area.maxX - reach ? right : w.frame.minX + reach
        floater.mascot.place(CGPoint(x: x, y: area.minY + area.height * 0.35), falling: true)
    }
    private var fitting: Fitting?
    @objc private func customise() {
        if customiser == nil {
            let f = Fitting(closet, style: floater.stage.style) { [unowned self] in
                guard $0 != floater.stage.style else { return }
                floater.mascot.wear($0); closet.worn = $0; present?.style = $0
            }
            let w = window("Customise", CustomiseView(fitting: f)); w.styleMask = [.titled, .closable, .miniaturizable]; w.center()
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
    @objc private func startTimer(_ i: NSMenuItem) { floater.mascot.count(Double(i.tag) * 60) }
    @objc private func focus() { floater.mascot.focus() }
    @objc private func stopCounting() { floater.mascot.stopCounting() }
    @objc private func otherTimer() {
        let field = NSTextField(frame: CGRect(x: 0, y: 0, width: 200, height: 24)); field.stringValue = "10"
        let a = NSAlert(); a.messageText = "Set a timer"; a.informativeText = "Type minutes, like 10, or minutes and seconds, like 1:30."
        a.accessoryView = field; a.addButton(withTitle: "Start"); a.addButton(withTitle: "Cancel"); a.window.initialFirstResponder = field
        NSApp.activate()
        while a.runModal() == .alertFirstButtonReturn {
            if let s = Countdown.read(field.stringValue) { floater.mascot.count(s); return }
            a.informativeText = "That isn't a time I can count. Try minutes, like 10, or 1:30, up to 10 hours."
        }
    }
    @objc private func toggleNotices() { preferences.notices.toggle() }
    @objc private func toggleActivities() { preferences.activities.toggle() }
    @objc private func toggleNudges() { preferences.nudges.toggle() }
    @objc private func toggleClimbs() { preferences.climbs.toggle() }
    @objc private func climb() { floater.mascot.askUp() }
    @objc private func toggleChat() { preferences.chatty.toggle() }
    @objc private func setSize(_ i: NSMenuItem) { preferences.height = Preferences.sizes[i.tag].height }
}
extension App: NSWindowDelegate {
    func windowWillClose(_ n: Notification) {
        switch n.object as? NSWindow {
        case customiser: floater.mascot.posing = false; customiser = nil; fitting = nil; present?.presets = closet.all
        case settings: settings = nil; present = nil
        case greeter: greeter = nil; preferences.welcomed(); arrive()   // she comes even if nobody was chosen
        default: break
        }
    }
}
extension App: NSMenuDelegate { func menuNeedsUpdate(_ m: NSMenu) { fill(m) } }

let app = NSApplication.shared
if let i = CommandLine.arguments.firstIndex(of: "--pictures"), i + 1 < CommandLine.arguments.count { try Portrait.save(to: CommandLine.arguments[i + 1]); exit(0) }   // for build.sh
let delegate = App()
app.delegate = delegate
app.setActivationPolicy(.accessory)
app.run()
