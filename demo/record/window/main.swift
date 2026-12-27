// Pictures the app's own customise window for the demo. Usage: window OUT.png   (see record.sh)
import SwiftUI
_ = NSApplication.shared
let name = "desktop-mascot-demo", d = UserDefaults(suiteName: name)!; d.removePersistentDomain(forName: name)
let fit = Fitting(Closet(d), style: Look.original.style) { _ in }; fit.name = "My Look"
let w = NSWindow(contentViewController: NSHostingController(rootView: CustomiseView(fitting: fit)))
w.appearance = NSAppearance(named: .aqua); w.setFrameOrigin(NSPoint(x: -9000, y: -9000)); w.orderFront(nil)
RunLoop.main.run(until: Date().addingTimeInterval(1.2))
let v = w.contentView!, s = v.bounds.size
let r = NSBitmapImageRep(bitmapDataPlanes: nil, pixelsWide: Int(s.width * 2), pixelsHigh: Int(s.height * 2), bitsPerSample: 8, samplesPerPixel: 4, hasAlpha: true, isPlanar: false, colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0)!
r.size = s; v.cacheDisplay(in: v.bounds, to: r)
try! r.representation(using: .png, properties: [:])!.write(to: URL(fileURLWithPath: CommandLine.arguments[1]))
d.removePersistentDomain(forName: name); exit(0)
