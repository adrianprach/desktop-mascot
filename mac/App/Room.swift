import SwiftUI

/// Pictures of the characters for the windows. `build.sh` has the app draw the starting ones into its own resources, so the welcome opens at once.
enum Portrait {
    /// Body heights shown, how far under the floor it starts, and width over height.
    static let tall: CGFloat = 1.35, below: CGFloat = 0.08, shape: CGFloat = 25 / 26

    static func draw(_ style: Style, waving: Bool = false) -> NSImage { autoreleasepool { NSImage(cgImage: poses(style, waving ? [true] : [false])[0], size: .zero) } }
    private static func poses(_ style: Style, _ waves: [Bool]) -> [CGImage] {
        let f = Floater(height: 700, style: style), m = f.mascot, floor: CGFloat = -30000
        m.chatty = false; f.stage.shadow.isHidden = true
        f.pointer = { [unowned m] in CGPoint(x: m.feet.x, y: floor + 560) }   // she looks straight ahead
        f.areaFor = { _ in CGRect(x: -32000, y: floor, width: 9000, height: 1500) }
        m.place(CGPoint(x: -28000, y: floor), falling: false)
        func run(_ s: Float) { for _ in 0..<Int(s * 30) { f.tick(1 / 30) } }
        run(1)
        return waves.map { wave in
            if wave { m.perform(.wave); run(1) }
            f.stage.frame(below: below, height: tall)
            return f.stage.image(1200, 1248)
        }
    }
    private static func file(_ look: Look, _ waving: Bool) -> String { "\(waving ? "wave" : "stand")-\(look.rawValue)" }
    private static var kept: [String: NSImage] = [:]
    static func of(_ look: Look, waving: Bool = false) -> NSImage {
        let name = file(look, waving)
        if let k = kept[name] { return k }
        let image = Bundle.main.url(forResource: name, withExtension: "png").flatMap { NSImage(contentsOf: $0) } ?? draw(look.style, waving: waving)
        kept[name] = image; return image
    }
    static func save(to folder: String) throws {
        for look in Look.allCases {
            try autoreleasepool {
                for (image, waving) in zip(poses(look.style, [false, true]), [false, true]) {
                    try NSBitmapImageRep(cgImage: image).representation(using: .png, properties: [:])!.write(to: URL(fileURLWithPath: folder).appendingPathComponent(file(look, waving) + ".png"))
                }
            }
        }
    }
}

extension Look {
    /// The wall and floor behind her in the windows.
    var room: (wall: Color, floor: Color) {
        func c(_ hex: Int) -> Color { Color(.sRGB, red: Double(hex >> 16) / 255, green: Double(hex >> 8 & 255) / 255, blue: Double(hex & 255) / 255) }
        switch self {
        case .original: return (c(0xc3ccd6), c(0xa63446))
        case .blazer: return (c(0xd9c2b4), c(0x44596e))
        case .buns: return (c(0xcdd3b4), c(0x6d5480))
        case .bob: return (c(0xb9d0cf), c(0x8a4a58))
        case .ponytail: return (c(0xc9bfd6), c(0x5d6244))
        case .pip: return (c(0xe6cf94), c(0x2f6148))
        case .mira: return (c(0xa9c6d6), c(0x6a4c8c))
        case .rei: return (c(0xd9c2b4), c(0x44596e))
        case .sora: return (c(0xa9c6d6), c(0x6a4c8c))
        case .zephyr: return (c(0xb9d0cf), c(0x8a4a58))
        case .kaelen: return (c(0xe6cf94), c(0x2f6148))
        case .damian: return (c(0xc3ccd6), c(0xa63446))
        case .bram: return (c(0xd6cfae), c(0x4f6b3f))
        }
    }
}
extension Style {
    /// The top of her head, in body heights.
    var crown: CGFloat { gender == .companion ? 0.88 * CGFloat(height.scale) : 0.95 * CGFloat(height.scale) + headwear.tall }
}
extension Color {
    static let ink = Color(.sRGB, red: 0.14, green: 0.10, blue: 0.13), paper = Color(.sRGB, red: 1, green: 0.99, blue: 0.97), wine = Color(.sRGB, red: 0.65, green: 0.20, blue: 0.27)
}
extension Font { static func display(_ size: CGFloat) -> Font { .system(size: size, weight: .black).width(.condensed) } }

/// Her picture, sized by body height and placed by her feet.
struct Figure: View {
    let image: NSImage, unit: CGFloat, feet: CGPoint
    var body: some View {
        let h = unit * Portrait.tall
        Image(nsImage: image).resizable().interpolation(.high).frame(width: h * Portrait.shape, height: h)
            .position(x: feet.x, y: feet.y + unit * Portrait.below - h / 2).allowsHitTesting(false).accessibilityHidden(true)
    }
}
/// What she says, as on the desktop. `foot` is the middle of its lower edge.
struct Bubble: View {
    let line: String, foot: CGPoint
    var body: some View {
        Text(line).font(.system(size: 14, weight: .semibold)).multilineTextAlignment(.center).foregroundStyle(Color.ink)
            .padding(.horizontal, 14).padding(.vertical, 9)
            .background(RoundedRectangle(cornerRadius: 14).fill(Color.paper).overlay(RoundedRectangle(cornerRadius: 14).strokeBorder(Color.ink, lineWidth: 1.5)))
            .frame(width: 214, height: 120, alignment: .bottom).position(x: foot.x, y: foot.y - 60)
    }
}
