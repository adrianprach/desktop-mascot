import AppKit

/// Flat pictures for the things she holds: pages of a newspaper and the face of a clock.
enum Press {
    private static func draw(_ w: Int, _ h: Int, _ how: (CGContext) -> Void) -> CGImage {
        let g = CGContext(data: nil, width: w, height: h, bitsPerComponent: 8, bytesPerRow: 0, space: CGColorSpace(name: CGColorSpace.sRGB)!, bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)!
        let was = NSGraphicsContext.current; NSGraphicsContext.current = NSGraphicsContext(cgContext: g, flipped: false); how(g); NSGraphicsContext.current = was
        return g.makeImage()!
    }
    private static func tone(_ r: CGFloat, _ g: CGFloat, _ b: CGFloat, _ a: CGFloat = 1) -> CGColor { CGColor(srgbRed: r / 255, green: g / 255, blue: b / 255, alpha: a) }
    private static let ink = tone(66, 60, 66)
    private static func write(_ s: String, _ x: CGFloat, _ y: CGFloat, _ size: CGFloat) {
        let t = NSAttributedString(string: s, attributes: [.font: NSFont(name: "Georgia-Bold", size: size) ?? .boldSystemFont(ofSize: size), .foregroundColor: NSColor(cgColor: ink)!])
        t.draw(at: CGPoint(x: x - t.size().width / 2, y: y))
    }

    /// One page, 296 by 384. Words are bars, since nobody could read them at her size; only the title is real.
    static func page(front: Bool, back: Bool) -> CGImage {
        draw(592, 768) { g in
            g.scaleBy(x: 2, y: 2); g.setFillColor(tone(236, 230, 216)); g.fill(CGRect(x: 0, y: 0, width: 296, height: 384))
            func column(_ x: CGFloat, _ w: CGFloat, _ from: CGFloat, _ to: CGFloat) {
                var y = from, n = 0; g.setFillColor(tone(66, 60, 66, 0.42))
                while y > to { g.fill(CGRect(x: x, y: y, width: n % 7 == 6 ? w * 0.55 : w, height: 4)); y -= n % 7 == 6 ? 15 : 9; n += 1 }
            }
            func bar(_ x: CGFloat, _ y: CGFloat, _ w: CGFloat, _ h: CGFloat) { g.setFillColor(ink); g.fill(CGRect(x: x, y: y, width: w, height: h)) }
            if front {
                write("openwaifu", 148, 326, 46); bar(16, 322, 264, 3); bar(16, 316, 264, 1.5)
                bar(16, 288, 250, 14); bar(16, 268, 180, 14)
                // The day's picture: a hill, a sun and a little cloud.
                let r = CGRect(x: 16, y: 126, width: 160, height: 128); g.saveGState(); g.clip(to: r)
                g.setFillColor(tone(188, 206, 212)); g.fill(r); g.setFillColor(tone(222, 150, 96)); g.fillEllipse(in: CGRect(x: 116, y: 200, width: 34, height: 34))
                g.setFillColor(tone(134, 160, 138)); g.fillEllipse(in: CGRect(x: -20, y: 60, width: 170, height: 116)); g.setFillColor(tone(104, 134, 118)); g.fillEllipse(in: CGRect(x: 80, y: 56, width: 170, height: 104))
                g.setFillColor(tone(246, 244, 238)); for (x, y, s) in [(40.0, 214.0, 22.0), (54, 218, 26), (72, 214, 20)] { g.fillEllipse(in: CGRect(x: x, y: y, width: s, height: s * 0.7)) }
                g.restoreGState(); g.setStrokeColor(ink); g.setLineWidth(2); g.stroke(r)
                column(190, 90, 248, 20); column(16, 74, 110, 20); column(102, 74, 110, 20)
            } else if back {
                // A crossword, half finished.
                bar(16, 352, 150, 14); column(190, 90, 360, 20)
                let dark: Set<Int> = [0, 4, 9, 13, 20, 24, 28, 35, 39, 44, 48]
                for i in 0..<49 { let c = CGRect(x: 16 + CGFloat(i % 7) * 23, y: 316 - CGFloat(i / 7) * 23, width: 23, height: 23); g.setFillColor(dark.contains(i) ? ink : tone(250, 247, 240)); g.fill(c); g.setStrokeColor(ink); g.setLineWidth(1.5); g.stroke(c); if [8, 10, 11, 12, 15, 22, 29].contains(i) { bar(c.minX + 8, c.minY + 6, 7, 11) } }
                column(16, 74, 156, 20); column(102, 74, 156, 20)
            } else { bar(16, 352, 200, 14); column(16, 80, 334, 20); column(108, 80, 334, 20); column(200, 80, 334, 20) }
        }
    }

    /// The clock's face: a red slice for what is left of a countdown, or hands for the time of day.
    static func dial(left: Float?, minute: Int) -> CGImage {
        draw(256, 256) { g in
            let c = CGPoint(x: 128, y: 128)
            g.setFillColor(tone(250, 246, 236)); g.fillEllipse(in: CGRect(x: 2, y: 2, width: 252, height: 252))
            func hand(_ turn: CGFloat, _ from: CGFloat, _ to: CGFloat, _ w: CGFloat) {
                let a = CGFloat.pi / 2 - turn * 2 * .pi; g.setStrokeColor(ink); g.setLineWidth(w); g.setLineCap(.round)
                g.move(to: CGPoint(x: c.x + cos(a) * from, y: c.y + sin(a) * from)); g.addLine(to: CGPoint(x: c.x + cos(a) * to, y: c.y + sin(a) * to)); g.strokePath()
            }
            if let left, left > 0 {
                g.setFillColor(tone(206, 70, 78)); g.move(to: c); g.addArc(center: c, radius: 92, startAngle: .pi / 2, endAngle: .pi / 2 - CGFloat(min(left, 0.9999)) * 2 * .pi, clockwise: true); g.closePath(); g.fillPath()
            }
            for i in 0..<12 { hand(CGFloat(i) / 12, i % 3 == 0 ? 98 : 106, 114, i % 3 == 0 ? 11 : 6) }
            if let left { hand(CGFloat(left), 0, 90, 10) } else { hand(CGFloat(minute) / 720, 0, 56, 13); hand(CGFloat(minute % 60) / 60, 0, 88, 9) }
            g.setFillColor(ink); g.fillEllipse(in: CGRect(x: 117, y: 117, width: 22, height: 22))
        }
    }
}
