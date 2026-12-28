// Pictures the app's own windows for the demo. Usage: window CUSTOMISE.png FOLDER   (see record.sh)
// The folder gets the welcome window with each character it visits, and the one after "Bring Him Over".
import SwiftUI
_ = NSApplication.shared
let name = "desktop-mascot-demo", d = UserDefaults(suiteName: name)!; d.removePersistentDomain(forName: name)
/// The room fills the window up to its top edge, as in the app.
protocol Edgeless { func fill() }
extension NSHostingView: Edgeless { func fill() { safeAreaRegions = [] } }
func shoot(_ file: String, _ size: NSSize? = nil, scale: CGFloat, _ view: some View) throws {
    let w = NSWindow(contentViewController: NSHostingController(rootView: view))
    if let size { (w.contentView as? any Edgeless)?.fill(); w.styleMask = [.titled, .closable, .fullSizeContentView]; w.titlebarAppearsTransparent = true; w.titleVisibility = .hidden; w.setContentSize(size) }
    w.appearance = NSAppearance(named: .aqua); w.setFrameOrigin(NSPoint(x: -9000, y: -9000)); w.orderFront(nil)
    RunLoop.main.run(until: Date().addingTimeInterval(1.2))
    let v = w.contentView!, s = v.bounds.size
    let r = NSBitmapImageRep(bitmapDataPlanes: nil, pixelsWide: Int(s.width * scale), pixelsHigh: Int(s.height * scale), bitsPerSample: 8, samplesPerPixel: 4, hasAlpha: true, isPlanar: false, colorSpaceName: .deviceRGB, bytesPerRow: 0, bitsPerPixel: 0)!
    r.size = s; v.cacheDisplay(in: v.bounds, to: r)
    try r.representation(using: .png, properties: [:])!.write(to: URL(fileURLWithPath: file)); w.close()
}
let fit = Fitting(Closet(d), style: Look.original.style) { _ in }; fit.name = "My Look"
try shoot(CommandLine.arguments[1], scale: 2, CustomiseView(fitting: fit))

var login = false
let preferences = Preferences(d, login: .init(isOn: { login }, set: { login = $0 }, waiting: { false }))
let folder = CommandLine.arguments[2], size = NSSize(width: 920, height: 660)
for who in [Look.original, .bob, .rei, .zephyr, .bram] { try shoot("\(folder)/who-\(who.rawValue).png", size, scale: 1.5, WelcomeView(preferences: preferences, who: who, bring: { _ in }, done: {})) }
try shoot("\(folder)/here.png", size, scale: 1.5, WelcomeView(preferences: preferences, who: .bram, arrived: true, bring: { _ in }, done: {}))
d.removePersistentDomain(forName: name); exit(0)
