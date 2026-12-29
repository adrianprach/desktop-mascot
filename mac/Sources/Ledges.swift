import Foundation

/// Where a window is, front ones first. Nothing about what it is or shows.
struct Pane: Equatable { var id: Int, frame: CGRect }

/// The top edge of a window, and the stretches of it that no other window covers.
struct Ledge {
    var id: Int, left: CGFloat, y: CGFloat, spans: [ClosedRange<CGFloat>]
    func holds(_ x: CGFloat) -> Bool { spans.contains { $0.contains(x) } }

    /// `side` keeps her off the corners, and `buttons` off the close, minimise and zoom buttons.
    static func all(_ panes: [Pane], in area: CGRect, side: CGFloat, buttons: CGFloat = 80) -> [Ledge] {
        panes.enumerated().compactMap { n, p in
            let f = p.frame, low = max(f.minX + buttons, area.minX) + side, high = min(f.maxX, area.maxX) - side
            guard f.width >= 240, f.height >= 120, f.maxY > area.minY, f.maxY <= area.maxY - 1, low < high else { return nil }
            var free = [low...high]
            for q in panes[..<n].map(\.frame) where q.minY < f.maxY + 4 && q.maxY > f.maxY - 4 {
                let a = q.minX - side, b = q.maxX + side
                free = free.flatMap { s -> [ClosedRange<CGFloat>] in
                    guard b > s.lowerBound && a < s.upperBound else { return [s] }
                    return (a > s.lowerBound ? [s.lowerBound...a] : []) + (b < s.upperBound ? [b...s.upperBound] : [])
                }
            }
            return free.isEmpty ? nil : Ledge(id: p.id, left: f.minX, y: f.maxY, spans: free)
        }
    }
}

extension Mascot {
    /// How far above her feet she rests when seated.
    var rest: CGFloat { stage.being.hang * height }
    var aloft: Bool { [.leap, .hang, .ledge].contains(mode) }
    /// Room she needs over an edge to sit there, and to be worth pulling herself up for a look.
    private var headroom: CGFloat { stage.being.headroom * height }

    func ledges(_ id: Int? = nil) -> [Ledge] { panes.map { Ledge.all($0(id), in: area, side: 0.17 * height) } ?? [] }
    /// Room to sit there, rather than only to hang from it.
    func fits(_ l: Ledge) -> Bool { area.maxY - l.y >= headroom }

    /// Off to a window, if one is worth it. Windows with room to sit come first.
    @discardableResult func climb() -> Bool {
        guard !posing, !hushed, !aloft, mode != .held, mode != .fall else { return false }
        let near = ledges().filter { $0.y - area.minY > (fits($0) ? 0.6 : 1.3) * height }
        guard let l = near.filter(fits).randomElement() ?? near.randomElement() else { return false }
        let spots = l.spans.map { s in min(max(feet.x + .random(in: -0.8...0.8) * height, s.lowerBound), s.upperBound) }
        let x = spots.min { abs($0 - feet.x) < abs($1 - feet.x) }!
        walk(to: x); grip = (l.id, x - l.left, l.y)
        return true
    }
    /// The window she holds on to, wherever it has gone. Nil when it is closed, hidden or covered.
    func follow() -> Bool {
        guard let g = grip, let l = ledges(g.id).first(where: { $0.id == g.id }), l.holds(l.left + g.x) || mode == .hang || mode == .leap else { return false }
        grip?.y = l.y; feet.x = l.left + g.x
        return mode != .ledge || fits(l)
    }
    /// A window edge she was dropped on.
    func caught(from old: CGFloat, to new: CGFloat) -> Ledge? {
        ledges().filter { fits($0) && $0.holds(feet.x) && old >= $0.y - 1 && new <= $0.y }.max { $0.y < $1.y }
    }
}
extension Look {
    /// Said now and then from up on a window.
    var upHigh: [String] {
        switch self {
        case .original: ["...Quiet up here."]
        case .blazer: ["Best seat in the house."]
        case .buns: ["Mm. Good ledge."]
        case .bob: ["I can see EVERYTHING!"]
        case .ponytail: ["Don't move this window."]
        case .pip: ["My lookout post."]
        case .mira: ["Naturally, I'm on top."]
        case .rei: ["Quiet. Good signal, too."]
        case .sora: ["A splendid view."]
        case .zephyr: ["All this... is mine."]
        case .kaelen: ["Good spot for a stakeout."]
        case .damian: ["The corner office. Finally."]
        case .bram: ["Best tree I ever climbed."]
        }
    }
}
