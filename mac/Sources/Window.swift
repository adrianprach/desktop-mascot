import SceneKit

final class TouchView: SCNView {
    var mascot: Mascot!
    var where_: () -> CGPoint = { NSEvent.mouseLocation }
    var makeMenu: () -> NSMenu? = { nil }
    override func acceptsFirstMouse(for event: NSEvent?) -> Bool { true }
    override func mouseDown(with event: NSEvent) {
        if event.modifierFlags.contains(.control) { rightMouseDown(with: event); return }
        mascot.press(where_())
    }
    override func mouseDragged(with event: NSEvent) { mascot.drag(where_()) }
    override func mouseUp(with event: NSEvent) { mascot.release() }
    override func rightMouseDown(with event: NSEvent) {
        if let menu = makeMenu() { NSMenu.popUpContextMenu(menu, with: event, for: self) }
    }
}
final class FreePanel: NSPanel {
    // Let her be carried anywhere, including past the menu bar.
    override func constrainFrameRect(_ r: NSRect, to screen: NSScreen?) -> NSRect { r }
    override var canBecomeKey: Bool { false }
}

/// What the pointer turns into over her: open to pat or pick her up, closed while it carries her.
enum Grasp { case open, closed }

/// A see-through window that follows her around. Only her body catches clicks.
final class Floater {
    let stage: Stage
    let mascot: Mascot
    let panel: FreePanel, view: TouchView, overlay: Overlay, cut = NSView(), ghost = Ghost(), stunts = Stunts()
    private var pressing: CGPoint?   // the button she was last sent to
    var pointer: () -> CGPoint = { NSEvent.mouseLocation }
    /// Told on every frame, because macOS lets the app in front change the pointer back at any time.
    var onGrasp: (Grasp?) -> Void = { _ in }
    var areaFor: (CGPoint) -> CGRect = Floater.screenArea
    var screenFor: (CGPoint) -> CGRect = { Floater.screen($0)?.frame ?? CGRect(x: 0, y: 0, width: 1200, height: 800) }

    static func screenArea(_ p: CGPoint) -> CGRect { screen(p)?.visibleFrame ?? CGRect(x: 0, y: 0, width: 1200, height: 800) }
    private static func screen(_ p: CGPoint) -> NSScreen? {
        let probe = CGPoint(x: p.x, y: p.y + 2)
        let screens = NSScreen.screens
        return screens.first { $0.frame.contains(probe) } ?? screens.min { distance($0.frame, probe) < distance($1.frame, probe) }
    }
    private static func distance(_ r: CGRect, _ p: CGPoint) -> CGFloat { hypot(max(r.minX - p.x, 0, p.x - r.maxX), max(r.minY - p.y, 0, p.y - r.maxY)) }

    convenience init(height: CGFloat, look: Look) { self.init(height: height, style: look.style) }
    init(height: CGFloat, style: Style = Look.original.style) {
        stage = Stage(style)
        mascot = Mascot(stage: stage)
        panel = FreePanel(contentRect: CGRect(x: 0, y: 0, width: 10, height: 10), styleMask: [.borderless, .nonactivatingPanel], backing: .buffered, defer: false)
        view = TouchView(frame: .zero, options: [SCNView.Option.preferLowPowerDevice.rawValue: true])
        overlay = Overlay()
        panel.isOpaque = false; panel.backgroundColor = .clear; panel.hasShadow = false
        panel.level = .floating; panel.hidesOnDeactivate = false; panel.isReleasedWhenClosed = false
        panel.collectionBehavior = [.canJoinAllSpaces, .fullScreenAuxiliary, .ignoresCycle]
        panel.ignoresMouseEvents = true
        view.mascot = mascot
        view.where_ = { [unowned self] in pointer() }
        view.scene = stage.scene; view.pointOfView = stage.camera
        view.backgroundColor = .clear; view.antialiasingMode = .multisampling4X
        view.rendersContinuously = true
        let content = NSView()
        content.wantsLayer = true
        panel.contentView = content
        cut.wantsLayer = true; cut.layer!.masksToBounds = true   // hides the part of her that is through a portal
        cut.addSubview(view); content.addSubview(cut); content.addSubview(overlay)
        mascot.onSay = { [unowned self] in overlay.say($0) }
        mascot.onPat = { [unowned self] in overlay.stars(at: headTop) }
        // A few stars where her finger lands.
        mascot.onPoke = { [unowned self] in
            guard let p = mascot.aim?.spot else { return }
            ghost.go(pressed: true)
            overlay.stars(at: CGPoint(x: p.x - mascot.feet.x + panel.frame.width / 2, y: p.y - mascot.feet.y + floorGap))
        }
        mascot.onKick = { [unowned self] in overlay.stars(at: CGPoint(x: panel.frame.width / 2 - CGFloat(mascot.aim?.facing ?? 0) * mascot.height * 0.2, y: floorGap + mascot.height * 0.2)) }
        resize(height)
    }
    private var floorGap: CGFloat { mascot.height * 0.08 }
    private var headTop: CGPoint { CGPoint(x: panel.frame.width / 2, y: floorGap + mascot.height * (stage.being.crown - mascot.sunk)) }

    /// Frames a second she needs now. SceneKit draws at the screen's full speed when asked for 60 on a faster screen,
    /// so ask for an even share of the screen's own rate instead: 48 on a 144 Hz screen, 40 on 120 Hz.
    var rate: Int {
        if [.idle, .sulk, .sleep, .sit, .chair, .ledge, .think, .hips, .behind, .own, .habit].contains(mascot.mode) { return 30 }
        let full = panel.screen?.maximumFramesPerSecond ?? 60
        return full > 60 ? full / Int((Double(full) / 50).rounded(.up)) : 60
    }
    /// A countdown has run out.
    func ring() { overlay.stars(at: headTop) }
    func resize(_ h: CGFloat) {
        mascot.height = h
        let size = CGSize(width: max(h * 1.9, 300), height: h * 1.2 + 90)
        panel.setContentSize(size)
        crop(CGRect(origin: .zero, size: size))
        view.frame = CGRect(origin: view.frame.origin, size: size); overlay.frame = view.frame
        stage.frame(below: 0.08, height: size.height / h)
    }
    /// Shows only this part of the window. Everything in it stays where it is.
    private func crop(_ r: CGRect) { if cut.frame != r { cut.frame = r; cut.setBoundsOrigin(r.origin) } }
    func tick(_ dt: Float) {
        let p = pointer()
        let spot = mascot.mode == .held ? p : mascot.feet, area = areaFor(spot), screen = screenFor(spot)
        mascot.tick(dt, pointer: p, area: area)
        stunts.show(steps: mascot.stairs, ball: mascot.ball, portals: mascot.portals, height: mascot.height)
        let gone = mascot.aim.flatMap { $0.early ? nil : $0 }   // no ghost while the window is still there
        if gone?.spot != pressing {
            pressing = gone?.spot
            if let a = gone { ghost.show(at: a.spot, minimise: a.minimise) } else { ghost.go(pressed: false) }
        }
        let origin = CGPoint(x: (mascot.feet.x - panel.frame.width / 2).rounded(), y: (mascot.feet.y - floorGap).rounded())
        // The window stays on one screen and she slides inside it instead. Across two screens it would be passed back and forth between them,
        // redrawn sharper or softer each time, which shows as a flicker.
        let size = panel.frame.size
        func kept(_ v: CGFloat, _ low: CGFloat, _ high: CGFloat) -> CGFloat { high > low ? min(max(v, low), high) : v }
        let home = CGPoint(x: kept(origin.x, screen.minX, screen.maxX - size.width), y: kept(origin.y, screen.minY, screen.maxY - size.height))
        let shift = CGPoint(x: origin.x - home.x, y: origin.y - home.y)
        if shift != view.frame.origin { view.setFrameOrigin(shift); overlay.setFrameOrigin(shift) }
        if home != panel.frame.origin { panel.setFrameOrigin(home) }
        let whole = CGRect(origin: .zero, size: size)
        if let c = mascot.cut { let x = min(max(c.x - home.x, 1), size.width - 1); crop(c.side > 0 ? CGRect(x: x, y: 0, width: size.width - x, height: size.height) : CGRect(x: 0, y: 0, width: x, height: size.height)) } else { crop(whole) }
        let catching = mascot.mode == .held || mascot.over(p)
        onGrasp(mascot.mode == .held ? .closed : catching ? .open : nil)
        if panel.ignoresMouseEvents == catching { panel.ignoresMouseEvents = !catching }
        overlay.place(head: headTop, visible: (area.minX - origin.x)...(area.maxX - origin.x))
        overlay.count(mascot.countdown.map { Countdown.words($0.left(mascot.now())) }, mascot.countdown?.kind, beside: CGPoint(x: headTop.x, y: headTop.y - mascot.height * 0.10), by: mascot.height * (stage.companion == nil ? 0.15 : 0.25), visible: (area.minX - origin.x)...(area.maxX - origin.x))
        overlay.music(mascot.mode == .dance || mascot.mode == .routine, at: headTop, spread: mascot.height * 0.26, dt: Double(dt))
        overlay.snoring(mascot.mode == .sleep, at: CGPoint(x: headTop.x + mascot.height * 0.12, y: headTop.y - 6), dt: Double(dt))
        overlay.puff(mascot.sighing, at: CGPoint(x: headTop.x - mascot.height * 0.11, y: headTop.y - mascot.height * (stage.companion == nil ? 0.17 : 0.36)))
        if view.preferredFramesPerSecond != rate { view.preferredFramesPerSecond = rate }
    }
}
