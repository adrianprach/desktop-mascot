import SceneKit

/// Scene and camera. One unit is a person's height, and the floor is at zero.
final class Stage {
    let scene = SCNScene()
    private(set) var being: Being
    /// Her body, for whatever only makes sense on a person. A companion has none.
    var body: Body { being as! Body }
    var companion: Creature? { being as? Creature }
    var style: Style { being.style }
    private static func make(_ style: Style) -> Being { style.gender == .companion ? Creature.make(style) : Body(style) }
    let camera = SCNNode(), chair = Chair(), props = Props()
    let shadow = SCNNode(geometry: SCNPlane(width: 0.32, height: 0.045))
    init(_ style: Style = Look.original.style) {
        being = Stage.make(style)
        scene.background.contents = NSColor.clear
        scene.rootNode.addChildNode(being.root)
        let soft = NSImage(size: NSSize(width: 64, height: 64), flipped: false) { _ in
            NSGradient(colors: [NSColor(white: 0, alpha: 0.38), NSColor(white: 0, alpha: 0.26), .clear])!.draw(in: NSBezierPath(ovalIn: NSRect(x: 0, y: 0, width: 64, height: 64)), relativeCenterPosition: .zero)
            return true
        }
        let m = shadow.geometry!.firstMaterial!
        m.lightingModel = .constant; m.diffuse.contents = soft; m.writesToDepthBuffer = false
        shadow.simdPosition = V3(0, -0.036, -0.6)
        scene.rootNode.addChildNode(shadow); scene.rootNode.addChildNode(chair.node); scene.rootNode.addChildNode(props.node)
        let c = SCNCamera()
        c.usesOrthographicProjection = true
        c.zNear = 0.1; c.zFar = 20
        camera.camera = c
        scene.rootNode.addChildNode(camera)
        frame(below: 0.08, height: 1.2); settle()
    }
    /// A companion brings its own seat and things to hold, and casts a wider shadow.
    private func settle() {
        shadow.simdScale = V3(companion == nil ? 1 : 1.35, 1, 1)
        if companion != nil { chair.node.isHidden = true; props.clear() }
    }
    func wear(_ look: Look) { wear(look.style) }
    /// Change her looks. Building takes about 0.2 s and a build holds some 100 MB, so only the one she wears is kept.
    func wear(_ style: Style) {
        guard style != being.style else { return }
        if style.build == being.style.build { being.restyle(style); return }
        let next = Stage.make(style)
        being.root.removeFromParentNode()
        being = next
        scene.rootNode.addChildNode(next.root); settle()
    }
    /// Show `height` units, starting `below` units under the floor.
    func frame(below: CGFloat, height: CGFloat) {
        camera.camera!.orthographicScale = Double(height / 2)
        let middle = Float(height / 2 - below), tilt: Float = 0.07
        camera.simdPosition = V3(0, middle + 5 * sin(tilt), 5 * cos(tilt))
        camera.simdEulerAngles = V3(-tilt, 0, 0)
    }
    func image(_ width: Int, _ height: Int) -> CGImage {
        let r = SCNRenderer(device: MTLCreateSystemDefaultDevice(), options: nil)
        r.scene = scene; r.pointOfView = camera
        let shot = r.snapshot(atTime: 0, with: CGSize(width: width, height: height), antialiasingMode: .multisampling4X)
        return shot.cgImage(forProposedRect: nil, context: nil, hints: nil)!
    }
}
