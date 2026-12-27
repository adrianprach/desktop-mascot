// Films the real mascot for the demo: every frame comes from the app's own `Floater`, ticked at 60 steps a second.
// The see-through picture is stored as two halves in one opaque video, her colours above and her outline (matte) below.
// Usage: record OUT.mp4 walk|chair|dance|kneel|stretch|dress|cast   (see record.sh)
import AppKit
import SceneKit

let out = CommandLine.arguments[1], shot = CommandLine.arguments[2]
let wide = shot == "walk" || shot == "cast"
let W = wide ? 1920 : 560, H = 960, floor = 70

final class Actor {
    let floater: Floater, tall: CGFloat
    var m: Mascot { floater.mascot }
    var x: CGFloat { m.feet.x + 29000 }
    init(_ style: Style, at x: CGFloat, tall: CGFloat) {
        self.tall = tall
        floater = Floater(height: tall, style: style)
        let floater = floater
        floater.mascot.chatty = false; floater.stage.shadow.isHidden = true
        floater.pointer = { CGPoint(x: floater.mascot.feet.x, y: -30000 + tall * 0.8) }
        floater.areaFor = { _ in CGRect(x: -32000, y: -30000, width: 9000, height: 1500) }
        m.place(CGPoint(x: x - 29000, y: -30000), falling: false)
    }
    func run(_ seconds: Float) { for _ in 0..<Int((seconds * 60).rounded()) { floater.tick(1 / 60) } }
    func picture() -> (CGImage, CGRect) {
        let w = tall * 1.3, h = tall * 1.35
        floater.stage.frame(below: 0.08, height: 1.35)
        return (floater.stage.image(Int(w), Int(h)), CGRect(x: x - w / 2, y: CGFloat(floor) - tall * 0.08, width: w, height: h))
    }
}

let encoder = Process(), pipe = Pipe()
encoder.executableURL = URL(fileURLWithPath: "/usr/bin/env")
encoder.arguments = ["ffmpeg", "-loglevel", "error", "-y", "-f", "rawvideo", "-pix_fmt", "rgba", "-s", "\(W)x\(H * 2)", "-r", "30", "-i", "-", "-c:v", "libx264", "-crf", "14", "-g", "15", "-pix_fmt", "yuv420p", "-movflags", "+faststart", out]
encoder.standardInput = pipe
try encoder.run()

func canvas(_ height: Int) -> CGContext {
    CGContext(data: nil, width: W, height: height, bitsPerComponent: 8, bytesPerRow: W * 4, space: CGColorSpace(name: CGColorSpace.sRGB)!, bitmapInfo: CGImageAlphaInfo.premultipliedLast.rawValue)!
}
let layer = canvas(H), bytes = W * H * 4
func film(_ actors: [Actor]) {
    autoreleasepool {
        layer.clear(CGRect(x: 0, y: 0, width: W, height: H))
        for a in actors { let (image, r) = a.picture(); layer.draw(image, in: r) }
        var frame = Data(bytes: layer.data!, count: bytes), matte = Data(count: bytes)
        frame.withUnsafeMutableBytes { f in matte.withUnsafeMutableBytes { m in
            let p = f.bindMemory(to: UInt8.self), q = m.bindMemory(to: UInt8.self)
            for i in stride(from: 0, to: bytes, by: 4) { let a = p[i + 3]; q[i] = a; q[i + 1] = a; q[i + 2] = a; q[i + 3] = 255; p[i + 3] = 255 }
        } }
        pipe.fileHandleForWriting.write(frame); pipe.fileHandleForWriting.write(matte)
    }
}
func roll(_ seconds: Float, _ actors: [Actor], each: (Int) -> Void = { _ in }) {
    for n in 0..<Int(seconds * 30) { each(n); actors.forEach { $0.run(1 / 30) }; film(actors) }
}

let start = Look.original.style
switch shot {
case "walk":
    let her = Actor(start, at: 300, tall: 700)
    her.run(0.5); her.m.walk(to: 1430 - 29000); her.run(0.4)
    var greeted = false
    roll(6, [her]) { n in if n % 15 == 0 { print(Double(n) / 30, Int(her.x)) }; if her.m.mode == .idle && !greeted { greeted = true; her.m.perform(.wave) } }
    print("walk ends at", her.x)
case "chair", "kneel", "dance", "stretch":
    let look: [String: Look] = ["chair": .buns, "kneel": .bob, "dance": .ponytail, "stretch": .blazer]
    let her = Actor(look[shot]!.style, at: 280, tall: 620)
    her.run(0.8)
    her.m.perform(["chair": .chair, "kneel": .sit, "dance": .dance, "stretch": .stretch][shot]!)
    roll(4.5, [her])
case "dress":
    let her = Actor(start, at: 280, tall: 760)
    her.run(1); her.m.perform(.hips); her.run(0.6)
    var s = start
    let changes: [(inout Style) -> Void] = [
        { $0.tied = .twins }, { $0.tied = .braids }, { $0.hair = .waves; $0.tied = .original; $0.fringe = .curtain }, { $0.hair = .bob; $0.hairColour = .rose },
        { $0.top = .hoodie; $0.topColour = .sky; $0.bottom = .trousers; $0.skirtColour = .grey },
        { $0.top = .duffle; $0.topColour = .original; $0.bottom = .skirt; $0.skirtColour = .charcoal; $0.scarf = true; $0.extraColour = .wine },
        { $0.headwear = .beanie }, { $0 = Closet.starters.first { $0.name == "Little Witch" }!.style }]
    roll(6.5, [her]) { n in if n >= 24, (n - 24) % 18 == 0, (n - 24) / 18 < changes.count { changes[(n - 24) / 18](&s); her.m.wear(s) } }
case "cast":
    let names = ["Lazy Sunday", "Winter Walk", "Gym Class", "Library Day", "Little Witch"]
    let all = names.enumerated().map { i, name in Actor(Closet.starters.first { $0.name == name }!.style, at: 260 + CGFloat(i) * 350, tall: 560) }
    all.forEach { $0.run(0.6) }
    let moves: [Mode] = [.wave, .dance, .stretch, .think, .spin]
    roll(4.5, all) { n in for (i, a) in all.enumerated() where n == 6 + i * 4 { a.m.perform(moves[i]) } }
default: fatalError("unknown shot \(shot)")
}
try pipe.fileHandleForWriting.close(); encoder.waitUntilExit(); exit(encoder.terminationStatus)
