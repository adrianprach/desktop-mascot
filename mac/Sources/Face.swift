import simd
import AppKit

/// Everything the face can do. Drawn as clean shapes, so it stays sharp at any size.
struct Expression: Hashable {
    var lid: CGFloat = 0        // 0 is her usual half-lidded look, 1 is shut
    var wide: CGFloat = 0       // surprise
    var happy = false
    var mouth: CGFloat = 0      // how far open
    var smile: CGFloat = 0
    var gaze = SIMD2<Double>(0, 0)     // -1...1
}

enum Face {
    /// The picture covers this patch of the head: x from -0.1 to 0.1, y from 0.75 to 0.95.
    static let size = 768
    static func draw(_ e: Expression, _ style: Style = Look.original.style) -> CGImage {
        let g = CGContext(data: nil, width: size, height: size, bitsPerComponent: 8, bytesPerRow: 0, space: CGColorSpace(name: CGColorSpace.sRGB)!, bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)!
        g.scaleBy(x: CGFloat(size) / 0.2, y: CGFloat(size) / 0.2)
        g.translateBy(x: 0.1, y: -0.75)
        func color(_ r: CGFloat, _ gr: CGFloat, _ b: CGFloat, _ a: CGFloat = 1) -> CGColor { CGColor(srgbRed: r / 255, green: gr / 255, blue: b / 255, alpha: a) }
        func tone(_ c: SIMD3<Double>, _ a: CGFloat = 1) -> CGColor { color(c.x, c.y, c.z, a) }
        let man = style.gender == .male   // lighter lashes, lower and heavier brows, a longer nose and a wider mouth
        let ink = color(38, 28, 28), form = style.eyes.form, (iris, rim) = style.eyeColour.tones, lifted = style.brows.lift
        g.setFillColor(color(236, 220, 208)); g.fill(CGRect(x: -0.1, y: 0.75, width: 0.2, height: 0.2))
        // Shade cast by the fringe.
        let cast = CGGradient(colorsSpace: CGColorSpace(name: CGColorSpace.sRGB)!, colors: [color(196, 160, 154, style.hair == .slicked ? 0.12 : 0.55), color(196, 160, 154, 0)] as CFArray, locations: [0, 1])!
        g.drawLinearGradient(cast, start: CGPoint(x: 0, y: 0.902), end: CGPoint(x: 0, y: 0.872), options: [.drawsBeforeStartLocation])
        g.setLineCap(.round); g.setLineJoin(.round)
        func P(_ x: CGFloat, _ y: CGFloat) -> CGPoint { CGPoint(x: x, y: y) }
        func line(_ a: CGPoint, _ c: CGPoint, _ b: CGPoint, _ width: CGFloat, _ color: CGColor) {
            g.setStrokeColor(color); g.setLineWidth(width)
            g.move(to: a); g.addQuadCurve(to: b, control: c); g.strokePath()
        }
        /// A brush stroke: fine at both ends, `width` in the middle.
        func brush(_ a: CGPoint, _ c: CGPoint, _ b: CGPoint, _ width: CGFloat, _ color: CGColor) {
            g.setFillColor(color); g.setStrokeColor(color); g.setLineWidth(0.0008)
            g.move(to: a); g.addQuadCurve(to: b, control: P(c.x, c.y + width)); g.addQuadCurve(to: a, control: P(c.x, c.y - width)); g.closePath()
            g.drawPath(using: .fillStroke)
        }
        // A faint flush on the cheeks.
        let flush = CGGradient(colorsSpace: CGColorSpace(name: CGColorSpace.sRGB)!, colors: [color(226, 150, 142, man ? 0.08 : 0.34), color(226, 150, 142, 0)] as CFArray, locations: [0, 1])!
        for side in [CGFloat(-1), 1] {
            g.saveGState(); g.translateBy(x: side * 0.046, y: 0.8190); g.scaleBy(x: 1, y: 0.58)
            g.drawRadialGradient(flush, startCenter: .zero, startRadius: 0, endCenter: .zero, endRadius: 0.0185, options: [])
            g.restoreGState()
        }
        for side in [CGFloat(-1), 1] {
            let cx = side * 0.0425, low: CGFloat = 0.8362
            /// `o` runs outward from the middle of the eye.
            func at(_ o: CGFloat, _ y: CGFloat) -> CGPoint { P(cx + side * o, y) }
            let top = (man ? 0.8545 : 0.8600) + form.tall + e.wide * 0.005
            let shut = e.happy ? 1 : max(e.lid, form.droop * (1 - min(1, e.wide)))
            // Tired shadow: a soft smudge with a few fine lines in it.
            for i in 0..<9 {
                let k = CGFloat(i) / 8
                line(at(-0.011 - 0.003 * k, low + 0.0000), at(0.002, low - 0.0065), at(0.018 + 0.002 * k, low - 0.0005), 0.0012 + 0.0062 * k, color(118, 84, 76, (man ? 0.05 : 0.10) * form.tired))
            }
            for i in 0..<4 {
                let d = CGFloat(i) * 0.0016
                brush(at(-0.013 + d * 1.2, low + 0.0010 - d), at(0.002, low - 0.0056 - d), at(0.020 - d * 1.4, low + 0.0004 - d), 0.0006, color(84, 58, 54, (man ? 0.15 : 0.55) * form.tired))
            }
            if style.eyes == .dots && shut < 0.95 {
                // Plain little ovals with one light in each.
                let tall = 0.0150 * (1 - shut * 0.8) + e.wide * 0.003, at = P(cx - side * 0.004 + CGFloat(e.gaze.x) * 0.004, 0.8470 + CGFloat(e.gaze.y) * 0.003)
                g.setFillColor(ink); g.fillEllipse(in: CGRect(x: at.x - 0.0062, y: at.y - tall, width: 0.0124, height: tall * 2))
                g.setFillColor(color(255, 252, 250, 0.9)); g.fillEllipse(in: CGRect(x: at.x - 0.0034, y: at.y + tall * 0.30, width: 0.0036, height: tall * 0.36))
            } else if shut < 0.95 {
                let lid = top - (top - low - 0.002) * shut, arch: CGFloat = 0.0118 * (1 - shut)
                let inner = at(-0.0200, lid - 0.0012), slant = form.tilt * (1 - shut), outer = at(0.0260, lid - 0.0012 - 0.0060 * (1 - shut) + slant), peak = at(0.000, lid + arch)
                let eye = CGMutablePath()
                eye.move(to: inner); eye.addQuadCurve(to: outer, control: peak)
                eye.addCurve(to: inner, control1: at(0.021, low - 0.0050 + slant * 0.45), control2: at(-0.014, low - 0.0050))
                g.saveGState()
                g.addPath(eye); g.clip()
                g.setFillColor(color(250, 246, 243)); g.fill(CGRect(x: cx - 0.03, y: 0.8, width: 0.06, height: 0.08))
                let ix = cx - side * 0.0012 + CGFloat(e.gaze.x) * 0.0052, iy = 0.8508 + CGFloat(e.gaze.y) * 0.003 + e.wide * 0.002
                let ball = CGRect(x: ix - 0.0138 * form.iris, y: iy - 0.0128 * form.iris, width: 0.0276 * form.iris, height: 0.034 * form.iris)
                g.setFillColor(tone(rim)); g.addPath(CGPath(roundedRect: ball, cornerWidth: 0.0137 * form.iris, cornerHeight: 0.0165 * form.iris, transform: nil)); g.fillPath()
                // Blue-grey, darker toward the lid.
                g.saveGState()
                g.addPath(CGPath(roundedRect: ball.insetBy(dx: 0.0024, dy: 0.0024), cornerWidth: 0.0137 * form.iris - 0.0024, cornerHeight: 0.0165 * form.iris - 0.0024, transform: nil)); g.clip()
                let shades = CGGradient(colorsSpace: CGColorSpace(name: CGColorSpace.sRGB)!, colors: iris.map { tone($0) } as CFArray, locations: [0, 0.5, 1])!
                g.drawLinearGradient(shades, start: P(ix, ball.minY), end: P(ix, lid + 0.002), options: [.drawsBeforeStartLocation, .drawsAfterEndLocation])
                g.setFillColor(tone(iris[2] - 4, 0.4)); g.fillEllipse(in: CGRect(x: ix - 0.006, y: iy - 0.004, width: 0.012, height: 0.014))
                g.restoreGState()
                // A soft glow low in the iris and one small catchlight, dim enough to stay sleepy.
                g.setFillColor(tone(iris[0] + 46, 0.45)); g.fillEllipse(in: CGRect(x: ix - 0.0066, y: ball.minY + 0.0032, width: 0.0132, height: 0.0062))
                g.setFillColor(color(255, 252, 250, 0.82)); g.fillEllipse(in: CGRect(x: ix - 0.0078, y: min(iy + 0.0052, lid + arch * 0.4 - 0.0062), width: 0.0040, height: 0.0050))
                // The lid's shadow follows its curve.
                line(at(-0.0200, lid - 0.0035), at(0.000, lid + arch - 0.0030), at(0.0260, lid - 0.0095 + slant), 0.0050, color(60, 48, 58, 0.26))
                g.restoreGState()
                brush(inner, peak, outer, man ? 0.0046 : 0.0064, ink)
                brush(at(0.004, lid + arch * 0.46), at(0.017, lid + arch * 0.42), at(0.0285, lid - 0.0070 * (1 - shut) + slant * 1.25), man ? 0.0018 : 0.0046, ink)
                brush(at(-0.0215, lid + 0.0012), at(-0.017, lid + 0.0020), at(-0.012, lid + 0.0030), 0.0010, ink)
                brush(at(0.0245, lid - 0.0030 * (1 - shut) + slant), at(0.0265, lid - 0.0090 * (1 - shut) + slant), at(0.0255, lid - 0.0150 * (1 - shut) + slant * 0.5), 0.0006, color(70, 50, 48))
                brush(at(0.008, low + 0.0010), at(0.015, low + 0.0014), at(0.021, low + 0.0055), 0.0004, color(80, 60, 58, 0.7))
                brush(at(-0.008, top + 0.0108), at(0.004, top + 0.0136), at(0.016, top + 0.0108), 0.0006, color(140, 108, 100, 0.8))
            } else if e.happy {
                brush(at(-0.020, 0.8430), at(0, 0.8690), at(0.022, 0.8430), 0.0034, ink)
            } else {
                brush(at(-0.020, 0.8450), at(0, 0.8330), at(0.0255, 0.8440), 0.0034, ink)
            }
            // Level brows, easing down at the outer end.
            let lift = (man ? 0.8765 : 0.8895) + e.wide * 0.004
            if style.brows == .furrowed {
                // Drawn together and down, with a crease between them.
                let thick: CGFloat = man ? 0.0050 : 0.0016
                brush(at(-0.0225, lift - 0.0058), at(0.004, lift + 0.0030), at(0.0240, lift + 0.0034), thick, man ? color(48, 36, 36) : color(74, 62, 58))
                brush(at(-0.0375, lift + 0.0030), at(-0.0362, lift - 0.0010), at(-0.0380, lift - 0.0052), 0.0005, color(150, 108, 98, 0.9))
                continue
            }
            brush(at(-0.018, lift + 0.0006 + lifted), at(0.002, lift + 0.0040 + lifted * 0.5), at(0.022, lift + (man ? 0.0002 : -0.0022)), man ? 0.0036 : 0.0011, man ? color(64, 46, 40) : color(74, 62, 58))
        }
        if man && style.brows == .furrowed { for s in [CGFloat(-1), 1] { brush(P(s * 0.0560, 0.8230), P(s * 0.0500, 0.8130), P(s * 0.0455, 0.8060), 0.0005, color(170, 122, 108, 0.5)) } }   // hollow cheeks
        if man { line(P(-0.0010, 0.8330), P(-0.0050, 0.8215), P(-0.0014, 0.8180), 0.0022, color(196, 150, 138, 0.5)) } else { line(P(-0.0012, 0.8245), P(-0.0040, 0.8205), P(-0.0014, 0.8185), 0.0016, color(196, 150, 138, 0.5)) }
        brush(P(-0.0012, 0.8205), P(-0.0026, 0.8180), P(-0.0002, 0.8160), 0.0008, color(84, 58, 54))
        // The mouth sits a little higher and smaller, to suit the short chin.
        g.saveGState(); g.translateBy(x: 0, y: man ? 0.7990 : 0.8005); g.scaleBy(x: man ? 1.12 : 0.90, y: man ? 1 : 0.90); g.translateBy(x: 0, y: -0.7950)
        if e.mouth > 0.08 {
            // Past 1 is a yawn: taller rather than wider.
            let h = 0.0035 + e.mouth * 0.010, w: CGFloat = 0.0085 + max(0, e.mouth - 1) * 0.0015
            let box = CGRect(x: -w, y: 0.7950 - h * 0.6, width: w * 2, height: h)
            g.setFillColor(color(150, 78, 80)); g.fillEllipse(in: box)
            g.setStrokeColor(ink); g.setLineWidth(0.0013); g.strokeEllipse(in: box)
        } else {
            let bend = 0.0014 - e.smile * 0.0075
            let smiling = e.smile > 0.2
            if style.mouth == .grin || (style.mouth == .smirk && smiling) {
                // A toothy grin, higher on one side.
                let up: CGFloat = smiling ? 0.0022 : 0.0006
                let grin = CGMutablePath()
                grin.move(to: P(-0.0165, 0.7965 + up)); grin.addQuadCurve(to: P(0.0175, 0.7980 + up), control: P(0.001, 0.7925)); grin.addQuadCurve(to: P(-0.0165, 0.7965 + up), control: P(0.002, 0.7815 - up))
                g.setFillColor(color(250, 244, 238)); g.addPath(grin); g.fillPath()
                g.saveGState(); g.addPath(grin); g.clip()
                for i in -3...3 { line(P(CGFloat(i) * 0.0042, 0.800), P(CGFloat(i) * 0.0042, 0.793), P(CGFloat(i) * 0.0042, 0.784), 0.0005, color(150, 120, 114, 0.6)) }
                g.restoreGState()
                g.setStrokeColor(ink); g.setLineWidth(0.0012); g.addPath(grin); g.strokePath()
            } else if style.mouth == .smirk {
                brush(P(-0.0165, 0.7955), P(0.001, 0.7885), P(0.0175, 0.7990), 0.0009, color(70, 44, 44))
                brush(P(0.0165, 0.8005), P(0.0185, 0.7995), P(0.0188, 0.7970), 0.0004, color(70, 44, 44))
            } else if style.mouth == .frown && !smiling {
                brush(P(-0.0115, 0.7915), P(0.000, 0.7995), P(0.0115, 0.7915), 0.0008, color(84, 56, 52))
            } else if style.mouth == .small && !smiling {
                brush(P(-0.0070, 0.7940), P(0, 0.7962), P(0.0070, 0.7940), 0.0007, color(84, 56, 52))
            } else if style.mouth == .cat {
                for s in [CGFloat(-1), 1] { brush(P(0, 0.7962), P(s * 0.0052, 0.7886 - e.smile * 0.0012), P(s * 0.0108, 0.7968), 0.0007, color(84, 56, 52)) }
            } else if style.mouth == .smile && !smiling {
                brush(P(-0.0108, 0.7962), P(0, 0.7912), P(0.0108, 0.7962), 0.0007, color(84, 56, 52))
            } else if smiling {
                brush(P(-0.0105, 0.7950 - bend * 0.3), P(0, 0.7950 + bend), P(0.0105, 0.7950 - bend * 0.3), 0.0007, color(84, 56, 52))
            } else {
                // At rest the line breaks in the middle, turning down a little at the corners.
                brush(P(-0.0112, 0.7938), P(-0.0070, 0.7958), P(-0.0024, 0.7950), 0.0007, color(84, 56, 52))
                brush(P(0.0024, 0.7950), P(0.0065, 0.7958), P(0.0104, 0.7938), 0.0007, color(84, 56, 52))
            }
        }
        g.restoreGState()
        if style.plaster {
            g.saveGState()
            // Flattened to suit the slope of her cheek, so it keeps its shape from the side too.
            let across = V3(1, 0, -0.80), up = V3(0, 1, 0.25), n = normalize(cross(across, up)), e = normalize(across), f = cross(n, e)
            g.translateBy(x: 0.0390, y: 0.8060)
            g.concatenate(CGAffineTransform(a: CGFloat(e.x), b: CGFloat(e.y), c: CGFloat(f.x), d: CGFloat(f.y), tx: 0, ty: 0)); g.rotate(by: -0.65)
            let strip = CGPath(roundedRect: CGRect(x: -0.0115, y: -0.0056, width: 0.023, height: 0.0112), cornerWidth: 0.003, cornerHeight: 0.003, transform: nil)
            g.setFillColor(color(214, 170, 140)); g.addPath(strip); g.fillPath()
            g.setFillColor(color(232, 200, 174)); g.fill(CGRect(x: -0.0044, y: -0.0052, width: 0.0088, height: 0.0104))
            g.setStrokeColor(color(96, 62, 54)); g.setLineWidth(0.0009); g.addPath(strip); g.strokePath()
            g.restoreGState()
        }
        return g.makeImage()!
    }
}
