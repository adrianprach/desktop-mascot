import AppKit

/// A see-through window for something out on the desktop, away from her own. Clicks go through it.
private func pane(_ level: Int) -> FreePanel {
    let p = FreePanel(contentRect: CGRect(x: 0, y: 0, width: 10, height: 10), styleMask: [.borderless, .nonactivatingPanel], backing: .buffered, defer: false)
    p.isOpaque = false; p.backgroundColor = .clear; p.hasShadow = false; p.ignoresMouseEvents = true
    p.level = NSWindow.Level(rawValue: NSWindow.Level.floating.rawValue + level); p.hidesOnDeactivate = false; p.isReleasedWhenClosed = false
    p.collectionBehavior = [.canJoinAllSpaces, .fullScreenAuxiliary, .ignoresCycle]
    let v = NSView(); v.wantsLayer = true; p.contentView = v
    return p
}

/// What she uses on her way to a button: steps that pop up under her feet, a ball to throw, and a pair of portals.
final class Stunts {
    let stairs = pane(-1), ball = pane(1), gates = [pane(-1), pane(-1)]
    private var rings: [CALayer] = [], tall: CGFloat = 0
    private var slabs: [CAShapeLayer] = [], shown: [CGPoint] = []
    private let round = CAShapeLayer(), stripe = CAShapeLayer()
    private let ink = CGColor(srgbRed: 0.24, green: 0.15, blue: 0.18, alpha: 1)

    init() {
        round.fillColor = CGColor(srgbRed: 0.88, green: 0.34, blue: 0.36, alpha: 1); round.strokeColor = ink
        stripe.fillColor = CGColor(srgbRed: 1, green: 0.96, blue: 0.90, alpha: 1); stripe.strokeColor = ink
        round.addSublayer(stripe); ball.contentView!.layer!.addSublayer(round)
        for l in [round, stripe] { l.contentsScale = 2 }
    }
    /// Seen nearly from the side, so she goes in along its middle: a glowing rim, dark inside, with rings leading in.
    private func build(_ h: CGFloat) {
        tall = h; rings.forEach { $0.removeFromSuperlayer() }
        rings = gates.enumerated().map { n, g in
            let size = CGSize(width: 0.34 * h, height: 1.24 * h), whole = CALayer(), glow = n == 0 ? CGColor(srgbRed: 0.62, green: 0.50, blue: 1, alpha: 1) : CGColor(srgbRed: 1, green: 0.52, blue: 0.72, alpha: 1)
            g.setContentSize(CGSize(width: size.width + 0.2 * h, height: size.height + 0.2 * h))
            whole.bounds = CGRect(origin: .zero, size: size); whole.position = CGPoint(x: g.frame.width / 2, y: g.frame.height / 2)
            for i in 0..<4 {
                let l = CAShapeLayer(), k = 1 - CGFloat(i) * 0.24; l.contentsScale = 2; l.frame = whole.bounds
                l.path = CGPath(ellipseIn: CGRect(x: size.width * (1 - k) / 2, y: size.height * (1 - k) / 2, width: size.width * k, height: size.height * k), transform: nil)
                l.strokeColor = glow.copy(alpha: i == 0 ? 1 : 0.6 - CGFloat(i) * 0.12); l.lineWidth = h * (i == 0 ? 0.022 : 0.008); l.fillColor = i == 0 ? CGColor(srgbRed: 0.17, green: 0.10, blue: 0.27, alpha: 1) : nil
                if i == 0 { l.shadowColor = glow; l.shadowOpacity = 0.9; l.shadowRadius = h * 0.03; l.shadowOffset = .zero }
                whole.addSublayer(l)
            }
            g.contentView!.layer!.addSublayer(whole); return whole
        }
    }
    private func show(_ portals: [(at: CGPoint, out: CGFloat)], _ h: CGFloat) {
        if !portals.isEmpty && tall != h { build(h) }
        for (i, g) in gates.enumerated() {
            guard i < portals.count, portals[i].out > 0 else { if g.isVisible { g.orderOut(nil) }; continue }
            let p = portals[i]
            rings[i].setAffineTransform(CGAffineTransform(scaleX: max(0.01, p.out * p.out), y: max(0.01, p.out)))
            g.setFrameOrigin(CGPoint(x: p.at.x - g.frame.width / 2, y: p.at.y - g.frame.height / 2)); if !g.isVisible { g.orderFrontRegardless() }
        }
    }
    /// Each frame. `out` is how far each step has come out, from 0 to 1.
    func show(steps: [(at: CGPoint, out: CGFloat)], ball b: (at: CGPoint, turn: CGFloat, seen: CGFloat)?, portals: [(at: CGPoint, out: CGFloat)] = [], height h: CGFloat) {
        CATransaction.begin(); CATransaction.setDisableActions(true); defer { CATransaction.commit() }
        show(portals, h)
        if steps.isEmpty { if !shown.isEmpty { shown = []; stairs.orderOut(nil) } }
        else {
            let wide = 0.36 * h, thick = 0.07 * h, places = steps.map(\.at)
            if places != shown {
                shown = places; slabs.forEach { $0.removeFromSuperlayer() }
                let box = places.reduce(CGRect.null) { $0.union(CGRect(x: $1.x - wide, y: $1.y - thick * 2, width: wide * 2, height: thick * 3)) }.integral
                stairs.setFrame(box, display: true)
                slabs = places.map { p in
                    let l = CAShapeLayer(); l.contentsScale = 2; l.bounds = CGRect(x: 0, y: 0, width: wide, height: thick); l.anchorPoint = CGPoint(x: 0.5, y: 1); l.position = CGPoint(x: p.x - box.minX, y: p.y - box.minY)
                    l.path = CGPath(roundedRect: l.bounds.insetBy(dx: 1, dy: 1), cornerWidth: thick * 0.4, cornerHeight: thick * 0.4, transform: nil)
                    l.fillColor = CGColor(srgbRed: 1, green: 0.90, blue: 0.80, alpha: 1); l.strokeColor = ink; l.lineWidth = max(1, h * 0.005)
                    stairs.contentView!.layer!.addSublayer(l); return l
                }
                stairs.orderFrontRegardless()
            }
            for (l, s) in zip(slabs, steps) { l.isHidden = s.out <= 0; l.setAffineTransform(CGAffineTransform(scaleX: max(0.01, s.out), y: max(0.01, s.out))) }
        }
        guard let b else { if ball.isVisible { ball.orderOut(nil) }; return }
        let d = (0.12 * h).rounded(), side = d + 8, box = CGRect(x: 0, y: 0, width: d, height: d)
        if ball.frame.width != side || round.path == nil {
            ball.setContentSize(CGSize(width: side, height: side)); round.bounds = box; round.position = CGPoint(x: side / 2, y: side / 2); stripe.frame = box
            round.path = CGPath(ellipseIn: box, transform: nil); round.lineWidth = max(1, h * 0.005); stripe.lineWidth = round.lineWidth * 0.7
            // A band round the middle, narrower at its ends.
            let band = CGMutablePath(); band.move(to: CGPoint(x: d * 0.04, y: d * 0.62)); band.addQuadCurve(to: CGPoint(x: d * 0.96, y: d * 0.62), control: CGPoint(x: d / 2, y: d * 0.80))
            band.addLine(to: CGPoint(x: d * 0.96, y: d * 0.38)); band.addQuadCurve(to: CGPoint(x: d * 0.04, y: d * 0.38), control: CGPoint(x: d / 2, y: d * 0.20)); band.closeSubpath()
            stripe.path = band
        }
        round.setAffineTransform(CGAffineTransform(rotationAngle: b.turn)); round.opacity = Float(b.seen)
        ball.setFrameOrigin(CGPoint(x: b.at.x - side / 2, y: b.at.y - side / 2))
        if !ball.isVisible { ball.orderFrontRegardless() }
    }
}
