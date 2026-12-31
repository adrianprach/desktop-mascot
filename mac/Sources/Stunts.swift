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

/// What she uses on her way to a button: steps that pop up under her feet, and a ball to throw.
final class Stunts {
    let stairs = pane(-1), ball = pane(1)
    private var slabs: [CAShapeLayer] = [], shown: [CGPoint] = []
    private let round = CAShapeLayer(), stripe = CAShapeLayer()
    private let ink = CGColor(srgbRed: 0.24, green: 0.15, blue: 0.18, alpha: 1)

    init() {
        round.fillColor = CGColor(srgbRed: 0.88, green: 0.34, blue: 0.36, alpha: 1); round.strokeColor = ink
        stripe.fillColor = CGColor(srgbRed: 1, green: 0.96, blue: 0.90, alpha: 1); stripe.strokeColor = ink
        round.addSublayer(stripe); ball.contentView!.layer!.addSublayer(round)
        for l in [round, stripe] { l.contentsScale = 2 }
    }
    /// Each frame. `out` is how far each step has come out, from 0 to 1.
    func show(steps: [(at: CGPoint, out: CGFloat)], ball b: (at: CGPoint, turn: CGFloat, seen: CGFloat)?, height h: CGFloat) {
        CATransaction.begin(); CATransaction.setDisableActions(true); defer { CATransaction.commit() }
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
