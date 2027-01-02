import AppKit

/// Where windows are on screen, from macOS. It needs no permission: names and contents are not asked for.
final class Spotter {
    private let queue = DispatchQueue(label: "windows", qos: .userInteractive)
    private var latest: [Pane] = [], looked = 0.0, whole = 0.0, moved = 0.0, busy = false

    /// Without a window to follow, looks at once. Following one, it looks aside: often while that window moves, and at all the others once a second.
    func glance(_ following: Int?) -> [Pane] {
        let now = CACurrentMediaTime()
        guard let id = following, now - looked < 2 else { latest = Spotter.all(Spotter.top); looked = now; whole = now; return latest }
        guard !busy, now - looked > (now - moved < 1 ? 1 / 60 : 0.1) else { return latest }
        busy = true; looked = now
        let full = now - whole > (now - moved < 1 ? 0.25 : 1), top = Spotter.top
        if full { whole = now }
        queue.async {
            let seen = full ? Spotter.all(top) : Spotter.one(id, top)
            DispatchQueue.main.async { [self] in
                busy = false
                let old = latest.first { $0.id == id }, new = seen.first { $0.id == id }
                if old != new { moved = CACurrentMediaTime() }
                if full { latest = seen } else if let new { latest = latest.map { $0.id == id ? new : $0 } } else { latest.removeAll { $0.id == id } }
            }
        }
        return latest
    }
    /// macOS counts down from the top of the first screen, and our windows up from its bottom.
    fileprivate static var top: CGFloat { NSScreen.screens.first?.frame.maxY ?? 0 }
    fileprivate static func all(_ top: CGFloat) -> [Pane] { read(CGWindowListCopyWindowInfo([.optionOnScreenOnly, .excludeDesktopElements], kCGNullWindowID), top) }
    fileprivate static func one(_ id: Int, _ top: CGFloat) -> [Pane] { read(CGWindowListCopyWindowInfo(.optionIncludingWindow, CGWindowID(id)), top) }
    private static func read(_ list: CFArray?, _ top: CGFloat) -> [Pane] {
        (list as? [[String: Any]] ?? []).compactMap { w in
            guard w[kCGWindowLayer as String] as? Int == 0, w[kCGWindowAlpha as String] as? Double ?? 0 > 0.1, w[kCGWindowIsOnscreen as String] as? Bool == true, let id = w[kCGWindowNumber as String] as? Int,
                  let b = w[kCGWindowBounds as String] as? NSDictionary, let r = CGRect(dictionaryRepresentation: b) else { return nil }
            return Pane(id: id, frame: CGRect(x: r.minX, y: top - r.maxY, width: r.width, height: r.height))
        }
    }
}

/// Notices when you close or minimise a window with its button: a click in the corner where the buttons are, and then the window goes.
/// macOS passes on clicks in other apps without any permission, unlike keys. Which app it was, or what the window showed, is not asked for.
final class ButtonWatch {
    private let queue = DispatchQueue(label: "buttons", qos: .userInteractive), pressed: (CGPoint, Bool) -> Void, near: (CGPoint, Bool) -> Void
    /// Where the pointer is, looked at while this is on.
    var pointer: () -> CGPoint = { NSEvent.mouseLocation }
    private var timer: Timer?, panes: [Pane] = [], looked = 0.0, busy = false, last = CGPoint.zero, beside: Int?, sent: [Int: Double] = [:]
    private var monitor: Any?, latest = 0
    init(near: @escaping (CGPoint, Bool) -> Void, pressed: @escaping (CGPoint, Bool) -> Void) { self.near = near; self.pressed = pressed }

    var on: Bool {
        get { monitor != nil }
        set {
            guard newValue != on else { return }
            if newValue { monitor = NSEvent.addGlobalMonitorForEvents(matching: .leftMouseDown) { [unowned self] _ in click(NSEvent.mouseLocation) }
                let t = Timer(timeInterval: 1 / 30, repeats: true) { [unowned self] _ in hover() }; RunLoop.main.add(t, forMode: .common); timer = t }
            else { NSEvent.removeMonitor(monitor!); monitor = nil; latest += 1; timer?.invalidate(); timer = nil; beside = nil; panes = [] }
        }
    }
    /// Thirty times a second, but only while the pointer moves. The windows are read again when it is near a corner, or half a second old.
    /// Two looks in a row have to agree, so sweeping past does nothing, and a window you do not close is left alone for a while.
    private func hover() {
        let p = pointer(), time = CACurrentMediaTime()
        guard !busy, NSEvent.pressedMouseButtons == 0, p != last || beside != nil else { return }
        last = p
        if Pane.near(p, panes) == nil && time - looked < 0.5 { beside = nil; return }
        busy = true; looked = time; let top = Spotter.top
        queue.async { [weak self] in
            let seen = Spotter.all(top)
            DispatchQueue.main.async {
                guard let self else { return }
                self.busy = false; guard self.on else { return }
                self.panes = seen
                guard let w = Pane.near(p, seen) else { self.beside = nil; return }
                defer { self.beside = w.id }
                guard self.beside == w.id, time - (self.sent[w.id] ?? -100) > 15 else { return }
                self.sent = self.sent.filter { time - $0.value < 15 }; self.sent[w.id] = time
                let spot = w.likely(p); self.near(spot, w.minimises(spot))
            }
        }
    }
    func click(_ p: CGPoint) {
        latest += 1; let mine = latest, top = Spotter.top
        queue.async { [weak self] in
            guard let pane = Pane.pressed(p, Spotter.all(top)) else { return }
            DispatchQueue.main.async { self?.wait(for: pane.id, p, pane.minimises(p), mine, tries: 50, missing: 0) }
        }
    }
    /// Up to two and a half seconds, for slow animations. Gone twice in a row, so a flicker does not count; still there means it was the zoom button, or an app asking whether to save.
    private func wait(for id: Int, _ p: CGPoint, _ minimise: Bool, _ mine: Int, tries: Int, missing: Int) {
        guard on, mine == latest else { return }
        if missing == 2 { pressed(p, minimise); return }
        guard tries > 0 else { return }
        DispatchQueue.main.asyncAfter(deadline: .now() + 0.05) { [weak self] in
            guard let self else { return }
            let top = Spotter.top
            queue.async { let gone = Spotter.one(id, top).isEmpty; DispatchQueue.main.async { self.wait(for: id, p, minimise, mine, tries: tries - 1, missing: gone ? missing + 1 : 0) } }
        }
    }
}
