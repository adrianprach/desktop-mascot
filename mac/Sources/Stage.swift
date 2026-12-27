import SceneKit

/// Scene and camera. One unit is the character's height, and the floor is at zero.
final class Stage {
    let scene = SCNScene()
    private(set) var body: Body
    var look: Look { body.look }
    private var wardrobe: [Look: Body] = [:]
    let camera = SCNNode(), chair = Chair()
    let shadow = SCNNode(geometry: SCNPlane(width: 0.32, height: 0.045))
    init(_ look: Look = .original) {
        body = Body(look); wardrobe[look] = body
        scene.background.contents = NSColor.clear
        scene.rootNode.addChildNode(body.root)
        let soft = NSImage(size: NSSize(width: 64, height: 64), flipped: false) { _ in
            NSGradient(colors: [NSColor(white: 0, alpha: 0.38), NSColor(white: 0, alpha: 0.26), .clear])!.draw(in: NSBezierPath(ovalIn: NSRect(x: 0, y: 0, width: 64, height: 64)), relativeCenterPosition: .zero)
            return true
        }
        let m = shadow.geometry!.firstMaterial!
        m.lightingModel = .constant; m.diffuse.contents = soft; m.writesToDepthBuffer = false
        shadow.simdPosition = V3(0, -0.036, -0.6)
        scene.rootNode.addChildNode(shadow); scene.rootNode.addChildNode(chair.node)
        let c = SCNCamera()
        c.usesOrthographicProjection = true
        c.zNear = 0.1; c.zFar = 20
        camera.camera = c
        scene.rootNode.addChildNode(camera)
        frame(below: 0.08, height: 1.2)
    }
    /// Swap in another character. Built once each, then kept.
    func wear(_ look: Look) {
        guard look != body.look else { return }
        let next = wardrobe[look] ?? Body(look)
        wardrobe[look] = next
        body.root.removeFromParentNode()
        body = next
        scene.rootNode.addChildNode(next.root)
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
