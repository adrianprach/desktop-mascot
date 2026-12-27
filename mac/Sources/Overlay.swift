import AppKit

/// Speech bubble, stars and snores, on a clear view above the 3D one.
/// These are ordinary layers on purpose: a SpriteKit overlay is drawn on SceneKit's thread and can crash when changed from the main one.
final class Overlay: NSView {
    private let bubble = CAShapeLayer(), text = CATextLayer()
    private var snore: TimeInterval = 0, tune: TimeInterval = 0, notes = 0
    private var size = CGSize.zero
    private let font = NSFont(name: "HiraginoSans-W6", size: 13) ?? .boldSystemFont(ofSize: 13)
    private let ink = NSColor(srgbRed: 0.2, green: 0.17, blue: 0.2, alpha: 1)
    private(set) var line = ""
    private let badge = CAShapeLayer(), digits = CATextLayer()
    private(set) var time: String?

    init() {
        super.init(frame: .zero)
        wantsLayer = true
        bubble.fillColor = CGColor(srgbRed: 1, green: 0.99, blue: 0.97, alpha: 1)
        bubble.strokeColor = CGColor(srgbRed: 0.1, green: 0.07, blue: 0.09, alpha: 1)
        bubble.lineWidth = 1.5; bubble.opacity = 0
        text.isWrapped = true; text.alignmentMode = .center
        bubble.addSublayer(text)
        badge.lineWidth = 1.5; badge.strokeColor = bubble.strokeColor; badge.isHidden = true
        digits.alignmentMode = .center; badge.addSublayer(digits); layer!.addSublayer(badge)
        layer!.addSublayer(bubble)
    }
    required init?(coder: NSCoder) { fatalError("Not used") }
    override func hitTest(_ point: NSPoint) -> NSView? { nil }
    private var scale: CGFloat { window?.backingScaleFactor ?? 2 }

    private func quietly(_ change: () -> Void) {
        CATransaction.begin(); CATransaction.setDisableActions(true); change(); CATransaction.commit()
    }
    func say(_ line: String) {
        self.line = line
        let words = NSAttributedString(string: line, attributes: [.font: font, .foregroundColor: ink])
        let s = words.boundingRect(with: CGSize(width: 200, height: 400), options: [.usesLineFragmentOrigin, .usesFontLeading]).size
        size = CGSize(width: ceil(s.width) + 30, height: ceil(s.height) + 18)
        quietly {
            bubble.bounds = CGRect(origin: .zero, size: size)
            bubble.path = CGPath(roundedRect: bubble.bounds, cornerWidth: 14, cornerHeight: 14, transform: nil)
            text.contentsScale = scale; text.string = words
            text.frame = CGRect(x: 13, y: 9, width: size.width - 26, height: size.height - 18)
        }
        let show = 2.4 + Double(line.count) * 0.05
        let fade = CAKeyframeAnimation(keyPath: "opacity")
        fade.values = [0, 1, 1, 0]; fade.keyTimes = [0, NSNumber(value: 0.15 / show), NSNumber(value: 1 - 0.3 / show), 1]; fade.duration = show
        bubble.add(fade, forKey: "show")
    }
    /// Keep the bubble above her head and inside the visible part of the screen.
    func place(head: CGPoint, visible: ClosedRange<CGFloat>) {
        guard bubble.animation(forKey: "show") != nil else { return }
        let half = size.width / 2 + 2
        let low = max(half, visible.lowerBound + half), high = min(bounds.width - half, visible.upperBound - half)
        let p = CGPoint(x: (low < high ? min(max(head.x, low), high) : head.x).rounded(), y: (head.y + size.height / 2 + 10).rounded())
        if p != bubble.position { quietly { bubble.position = p } }
    }
    /// The time left on a countdown, on a little badge beside her.
    func count(_ words: String?, _ kind: Countdown.Kind?, beside head: CGPoint, by gap: CGFloat, visible: ClosedRange<CGFloat>) {
        if words != time {
            time = words
            quietly {
                badge.isHidden = words == nil
                guard let words else { return }
                let t = NSAttributedString(string: words, attributes: [.font: NSFont.monospacedDigitSystemFont(ofSize: 12, weight: .bold), .foregroundColor: NSColor.white]), s = t.size()
                badge.fillColor = kind == .rest ? CGColor(srgbRed: 0.27, green: 0.47, blue: 0.38, alpha: 1) : kind == .focus ? CGColor(srgbRed: 0.29, green: 0.36, blue: 0.55, alpha: 1) : CGColor(srgbRed: 0.62, green: 0.16, blue: 0.23, alpha: 1)
                badge.bounds = CGRect(x: 0, y: 0, width: ceil(s.width) + 18, height: ceil(s.height) + 7)
                badge.path = CGPath(roundedRect: badge.bounds, cornerWidth: badge.bounds.height / 2, cornerHeight: badge.bounds.height / 2, transform: nil)
                digits.contentsScale = scale; digits.string = t; digits.frame = CGRect(x: 0, y: 3.5, width: badge.bounds.width, height: ceil(s.height))
            }
        }
        guard words != nil else { return }
        let half = badge.bounds.width / 2, right = head.x + gap + half, side: CGFloat = right + half + 2 > min(visible.upperBound, bounds.width) ? -1 : 1
        let p = CGPoint(x: (head.x + side * (gap + half)).rounded(), y: head.y.rounded())
        if p != badge.position { quietly { badge.position = p } }
    }
    /// Show something that drifts away and removes itself.
    private func drift(_ l: CALayer, by d: CGPoint, time: Double, delay: Double = 0, grow: CGFloat = 1, turn: CGFloat = 0) {
        func change(_ key: String, _ values: [Any], _ times: [NSNumber]? = nil) -> CAAnimation {
            let a = CAKeyframeAnimation(keyPath: key); a.values = values; a.keyTimes = times; return a
        }
        let all = CAAnimationGroup()
        all.animations = [change("position", [NSValue(point: l.position), NSValue(point: CGPoint(x: l.position.x + d.x, y: l.position.y + d.y))]),
                          change("transform.scale", [0.2, 1, grow], [0, 0.15, 1]), change("transform.rotation.z", [0, turn]), change("opacity", [1, 1, 0], [0, 0.6, 1])]
        all.duration = time; all.beginTime = CACurrentMediaTime() + delay
        l.opacity = 0
        quietly { layer!.addSublayer(l) }
        l.add(all, forKey: "drift")
        DispatchQueue.main.asyncAfter(deadline: .now() + time + delay + 0.1) { l.removeFromSuperlayer() }
    }
    func stars(at p: CGPoint) {
        for i in 0..<3 {
            let path = CGMutablePath()
            for k in 0..<10 {
                let a = CGFloat(k) * .pi / 5, r: CGFloat = k % 2 == 0 ? 8 : 3.6
                let q = CGPoint(x: sin(a) * r, y: cos(a) * r)
                k == 0 ? path.move(to: q) : path.addLine(to: q)
            }
            path.closeSubpath()
            let star = CAShapeLayer()
            star.path = path; star.lineWidth = 1
            star.fillColor = CGColor(srgbRed: 1, green: 0.78, blue: 0.3, alpha: 1); star.strokeColor = CGColor(srgbRed: 0.3, green: 0.2, blue: 0.1, alpha: 1)
            star.position = CGPoint(x: p.x + CGFloat(i - 1) * 34, y: p.y)
            drift(star, by: CGPoint(x: CGFloat(i - 1) * 12, y: 42), time: 1, delay: Double(i) * 0.12, turn: 0.8)
        }
    }
    func snoring(_ on: Bool, at p: CGPoint, dt: TimeInterval) {
        guard on else { snore = 0; return }
        snore += dt
        guard snore > 1.1 else { return }
        snore = 0
        letter("z", NSColor(srgbRed: 0.62, green: 0.55, blue: 0.85, alpha: 1), at: p, by: CGPoint(x: 24, y: 46), time: 2.4, grow: 1.7)
    }
    private var puffed = false
    /// One little cloud for each sigh.
    func puff(_ on: Bool, at p: CGPoint) {
        defer { puffed = on }
        guard on && !puffed else { return }
        let path = CGMutablePath(); for (x, y, r) in [(0.0, 0.0, 5.0), (-6.0, -2.0, 3.8), (5.5, -2.5, 3.4)] { path.addEllipse(in: CGRect(x: x - r, y: y - r, width: r * 2, height: r * 2)) }
        let cloud = CAShapeLayer(); cloud.path = path; cloud.position = p
        cloud.fillColor = CGColor(srgbRed: 0.93, green: 0.95, blue: 0.98, alpha: 0.95); cloud.shadowOpacity = 0.35; cloud.shadowRadius = 1.5; cloud.shadowOffset = .zero
        drift(cloud, by: CGPoint(x: -26, y: 6), time: 1.5, grow: 1.7)
    }
    /// Notes float up on alternate sides while she dances.
    func music(_ on: Bool, at p: CGPoint, spread: CGFloat, dt: TimeInterval) {
        guard on else { tune = 0; return }
        tune += dt
        guard tune > 0.9 else { return }
        tune = 0; notes += 1
        let side: CGFloat = notes % 2 == 0 ? 1 : -1
        letter(notes % 3 == 0 ? "♫" : "♪", NSColor(srgbRed: 0.80, green: 0.27, blue: 0.36, alpha: 1), at: CGPoint(x: p.x + side * spread, y: p.y - spread * 0.6), by: CGPoint(x: side * 14, y: 48), time: 1.8, grow: 1.3)
    }
    private func letter(_ s: String, _ color: NSColor, at p: CGPoint, by d: CGPoint, time: Double, grow: CGFloat) {
        let l = CATextLayer()
        l.contentsScale = scale * 2
        l.string = NSAttributedString(string: s, attributes: [.font: NSFont(name: "HiraginoSans-W6", size: 15) ?? font, .foregroundColor: color])
        l.bounds = CGRect(x: 0, y: 0, width: 20, height: 24); l.position = p
        drift(l, by: d, time: time, grow: grow)
    }
}
