import AppKit
import SceneKit
// Renders for the comparison tools.
//   pose OUT.png            Original facing front with her arms out, like the photo
//   pose --sheet FOLDER     every character from the front, side and back, like the character sheet
func save(_ image: CGImage, _ path: String) { try! NSBitmapImageRep(cgImage: image).representation(using: .png, properties: [:])!.write(to: URL(fileURLWithPath: path)) }
let stage = Stage(.sailor)
stage.shadow.isHidden = true
if CommandLine.arguments[1] == "--sheet" {
    stage.frame(below: 0.06, height: 1.12)
    for look in Look.allCases {
        stage.wear(look == .original ? .sailor : look.style)
        for (view, turn) in [("front", Float(0)), ("side", -.pi / 2), ("back", .pi)] {
            stage.body.root.simdEulerAngles = V3(0, turn, 0)
            save(stage.image(1300, 1600), CommandLine.arguments[2] + "/\(look.rawValue)-\(view).png")
        }
        stage.body.root.simdEulerAngles = .zero
    }
    exit(0)
}
let b = stage.body
var pose = Stance()
for i in 0..<2 { for (k, a) in [Float(1.30), 0.19, 0.10].enumerated() { pose.limbs[k * 2 + i] = simd_quatf(angle: (i == 0 ? -1 : 1) * a, axis: V3(0, 0, 1)) } }
b.hold(pose, grounded: true)
stage.frame(below: 0.04, height: 1.2)
save(stage.image(4000, 4800), CommandLine.arguments[1])
