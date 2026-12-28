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
    private static var top: CGFloat { NSScreen.screens.first?.frame.maxY ?? 0 }
    private static func all(_ top: CGFloat) -> [Pane] { read(CGWindowListCopyWindowInfo([.optionOnScreenOnly, .excludeDesktopElements], kCGNullWindowID), top) }
    private static func one(_ id: Int, _ top: CGFloat) -> [Pane] { read(CGWindowListCopyWindowInfo(.optionIncludingWindow, CGWindowID(id)), top) }
    private static func read(_ list: CFArray?, _ top: CGFloat) -> [Pane] {
        (list as? [[String: Any]] ?? []).compactMap { w in
            guard w[kCGWindowLayer as String] as? Int == 0, w[kCGWindowAlpha as String] as? Double ?? 0 > 0.1, w[kCGWindowIsOnscreen as String] as? Bool == true, let id = w[kCGWindowNumber as String] as? Int,
                  let b = w[kCGWindowBounds as String] as? NSDictionary, let r = CGRect(dictionaryRepresentation: b) else { return nil }
            return Pane(id: id, frame: CGRect(x: r.minX, y: top - r.maxY, width: r.width, height: r.height))
        }
    }
}
