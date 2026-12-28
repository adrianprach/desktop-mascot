// Films the real mascot for the demo: every frame comes from the app's own `Floater`, ticked at 60 steps a second.
// The see-through picture is stored as two halves in one opaque video, her colours above and her outline (matte) below.
// Usage: record OUT.mp4 walk|chair|dance|kneel|stretch|dress|pip|mira|rei|sora|zephyr|kaelen|bram|cast, or the name of a habit   (see record.sh)
import AppKit
import SceneKit

let out = CommandLine.arguments[1], shot = CommandLine.arguments[2]
let wide = ["walk", "cast", "bram"].contains(shot)
let habit = Habit(rawValue: shot)
let W = wide ? 1920 : habit != nil || ["pip", "mira", "rei", "sora", "zephyr", "kaelen"].contains(shot) ? 800 : 560, H = 960

final class Actor {
    let floater: Floater, tall: CGFloat, floor: CGFloat
    var m: Mascot { floater.mascot }
    var x: CGFloat { m.feet.x + 29000 }
    init(_ style: Style, at x: CGFloat, tall: CGFloat, floor: CGFloat = 70) {
        self.tall = tall; self.floor = floor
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
        return (floater.stage.image(Int(w), Int(h)), CGRect(x: x - w / 2, y: floor - tall * 0.08, width: w, height: h))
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

func ready(_ name: String) -> Style { Closet.starters.first { $0.name == name }!.style }
let start = Look.original.style
switch shot {
case "walk":
    let her = Actor(start, at: 300, tall: 700)
    her.run(0.5); her.m.walk(to: 1430 - 29000); her.run(0.4)
    var greeted = false
    roll(6, [her]) { n in if n % 15 == 0 { print(Double(n) / 30, Int(her.x)) }; if her.m.mode == .idle && !greeted { greeted = true; her.m.perform(.wave) } }
    print("walk ends at", her.x)
case "chair", "kneel", "dance", "stretch":
    let look: [String: Look] = ["chair": .bram, "kneel": .bob, "dance": .ponytail, "stretch": .rei]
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
        { $0.headwear = .beanie }, { $0 = ready("Little Witch") }]
    roll(6.5, [her]) { n in if n >= 24, (n - 24) % 18 == 0, (n - 24) / 18 < changes.count { changes[(n - 24) / 18](&s); her.m.wear(s) } }
case "pip", "mira":
    // Close enough to see their faces, with the feet below the picture.
    let her = Actor(shot == "pip" ? Look.pip.style : ready("Mira"), at: 400, tall: 1300, floor: -440)
    her.run(1)
    roll(4.5, [her]) { n in if n == (shot == "pip" ? 12 : 24) { if shot == "pip" { her.m.perform(.own) } else { her.m.perform(.lean) } } }
case "rei", "sora", "zephyr", "kaelen":
    // Four doors side by side, each in his own pose.
    let him = Actor(ready(shot.capitalized), at: 400, tall: 1050, floor: -250)
    him.run(1)
    roll(4, [him]) { n in if n == 6 + ["rei", "sora", "zephyr", "kaelen"].firstIndex(of: shot)! * 5 { him.m.perform(.own) } }
case "bram":
    // He waddles in, then opens his arms for a hug.
    let him = Actor(Look.bram.style, at: 1960, tall: 860)
    him.run(0.5); him.m.walk(to: 1400 - 29000); him.run(0.5)
    var hugged = false
    roll(6.4, [him]) { n in if him.m.mode == .idle && !hugged { hugged = true; print("bram arrives after", Double(n) / 30); him.m.perform(.own) } }
case "cast":
    let all = ["Lazy Sunday", "Rei", "Pip", "Kaelen", "Bram", "Mira", "Zephyr", "Sora"].enumerated().map { i, name in Actor(ready(name), at: 170 + CGFloat(i) * 226, tall: 510) }
    all.forEach { $0.run(0.6) }
    let moves: [Mode] = [.wave, .own, .dance, .hips, .dance, .own, .spin, .wave]
    roll(4.8, all) { n in for (i, a) in all.enumerated() where n == 6 + i * 4 { a.m.perform(moves[i]) } }
default:
    guard let habit else { fatalError("unknown shot \(shot)") }
    let looks: [Habit: Style] = [.phone: Look.blazer.style, .can: Look.sora.style, .twirl: Look.ponytail.style, .shiver: Look.bob.style, .pen: ready("Library Day"), .nails: Look.buns.style, .paper: Look.kaelen.style, .rest: ready("Pyjamas")]
    let her = Actor(looks[habit] ?? start, at: 400, tall: 620)
    if habit == .paper { let m = her.m; her.floater.pointer = { CGPoint(x: m.feet.x + 3000, y: -29500) } }   // nobody near enough to look up at
    her.run(0.8); her.m.perform(habit)
    for _ in 0..<300 where her.m.mode != .habit { her.run(1 / 30) }   // sitting down first, for those on the chair
    her.run(0.6)
    roll(6.4, [her])
}
try pipe.fileHandleForWriting.close(); encoder.waitUntilExit(); exit(encoder.terminationStatus)
