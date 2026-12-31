import AppKit

/// The close or minimise button of a window that has gone, left behind for her to press. A tiny window of its own, just behind her, that lets clicks through.
final class Ghost {
    static let size: CGFloat = 48
    let panel = FreePanel(contentRect: CGRect(x: 0, y: 0, width: Ghost.size, height: Ghost.size), styleMask: [.borderless, .nonactivatingPanel], backing: .buffered, defer: false)
    private let button = CAShapeLayer(), sign = CAShapeLayer()
    private(set) var spot: CGPoint?

    init() {
        panel.isOpaque = false; panel.backgroundColor = .clear; panel.hasShadow = false; panel.ignoresMouseEvents = true
        panel.level = NSWindow.Level(rawValue: NSWindow.Level.floating.rawValue - 1); panel.hidesOnDeactivate = false; panel.isReleasedWhenClosed = false
        panel.collectionBehavior = [.canJoinAllSpaces, .fullScreenAuxiliary, .ignoresCycle]
        let v = NSView(frame: CGRect(x: 0, y: 0, width: Ghost.size, height: Ghost.size)); v.wantsLayer = true; panel.contentView = v
        button.frame = v.bounds.insetBy(dx: Ghost.size / 2 - 8, dy: Ghost.size / 2 - 8)
        button.path = CGPath(ellipseIn: button.bounds.insetBy(dx: 0.5, dy: 0.5), transform: nil); button.lineWidth = 1
        button.shadowOpacity = 0.3; button.shadowRadius = 2; button.shadowOffset = CGSize(width: 0, height: -1)
        sign.frame = button.bounds; sign.lineWidth = 1.6; sign.lineCap = .round; sign.fillColor = nil; sign.strokeColor = CGColor(srgbRed: 0.25, green: 0.08, blue: 0.02, alpha: 0.75)
        for l in [button, sign] { l.contentsScale = 2 }
        button.addSublayer(sign); v.layer!.addSublayer(button)
    }
    func show(at p: CGPoint, minimise: Bool) {
        spot = p
        button.fillColor = minimise ? CGColor(srgbRed: 1, green: 0.74, blue: 0.18, alpha: 1) : CGColor(srgbRed: 1, green: 0.37, blue: 0.34, alpha: 1)
        button.strokeColor = minimise ? CGColor(srgbRed: 0.85, green: 0.58, blue: 0.10, alpha: 1) : CGColor(srgbRed: 0.85, green: 0.25, blue: 0.22, alpha: 1)
        let line = CGMutablePath()
        for (a, b) in minimise ? [((4.5, 8.0), (11.5, 8.0))] : [((5.4, 5.4), (10.6, 10.6)), ((5.4, 10.6), (10.6, 5.4))] { line.move(to: CGPoint(x: a.0, y: a.1)); line.addLine(to: CGPoint(x: b.0, y: b.1)) }
        sign.path = line
        button.removeAllAnimations(); button.opacity = 1
        panel.setFrameOrigin(CGPoint(x: p.x - Ghost.size / 2, y: p.y - Ghost.size / 2)); panel.orderFrontRegardless()
        // A slow throb, so it is seen waiting.
        let throb = CABasicAnimation(keyPath: "transform.scale"); throb.fromValue = 1; throb.toValue = 1.15; throb.duration = 0.45; throb.autoreverses = true; throb.repeatCount = .infinity
        button.add(throb, forKey: "throb")
    }
    /// Pushed in and then gone with a pop, or only faded away when she was stopped on her way.
    func go(pressed: Bool) {
        guard spot != nil else { return }
        spot = nil; button.removeAllAnimations()
        CATransaction.begin(); CATransaction.setDisableActions(true); button.opacity = 0; CATransaction.commit()
        let size = CAKeyframeAnimation(keyPath: "transform.scale"); size.values = pressed ? [1, 0.6, 1.9] : [1, 1]; size.keyTimes = pressed ? [0, 0.35, 1] : [0, 1]
        let fade = CAKeyframeAnimation(keyPath: "opacity"); fade.values = [1, 1, 0]; fade.keyTimes = [0, 0.4, 1]
        let both = CAAnimationGroup(); both.animations = [size, fade]; both.duration = 0.28; button.add(both, forKey: "go")
        DispatchQueue.main.asyncAfter(deadline: .now() + 0.35) { [weak self] in if let self, spot == nil { panel.orderOut(nil) } }
    }
}
